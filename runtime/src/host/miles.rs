//! The Miles Sound System 6 (`mss32.dll`), as FAKK 2's engine uses it,
//! played by the runtime's mixer.
//!
//! The engine loads `snddrivers/mss32.dll` with LoadLibrary and asks for 62
//! functions by name (`_AIL_start_sample@4` and so on, all stdcall). Instead
//! of recompiling Miles and its providers (its MP3 decoder is MMX code), the
//! runtime answers them: `LoadLibrary` gives `MODULE`, `GetProcAddress` a
//! thunk to one of the functions here.
//!
//! Samples come as whole files in guest memory: plain PCM WAV (all of the
//! game's .wav files are PCM, 8 or 16 bits, mostly 22050 Hz mono) or MP3
//! (music and speech), decoded once with symphonia and kept by the file's
//! address, size and first bytes. 2D samples have a volume and a pan; 3D
//! samples (the engine's positional sound) get a volume from their distance to
//! the listener and a pan from their direction, as Miles' own 2D positional
//! provider did.
//!
//! The 3D providers are the original's five (`DRIVERS`), which the engine
//! picks by name from `s_milesdriver`. They differ in the reverb: how loud
//! each sample goes into the room the game sets (`room_send`). The room is one
//! of the 26 EAX environments.
//!
//! 3D samples are rendered by OpenAL Soft (`recomp-audio3d`), and a second,
//! one-channel stream of each goes into the room's reverb; both are added to
//! the runtime's mix. What they're rendered for follows the driver and the
//! game's speaker setting (`layout_for`): in plain stereo each sample is a
//! stereo stream with those left and right levels, as it is; for headphones,
//! four speakers and the matrix encoding it's one channel at one level, which
//! OpenAL places by its direction. Four speakers add a pair of rear channels to
//! the mix; music and 2D samples stay in front. Where a sample is and how it
//! loops stays here, counted as for 2D samples; a stream is only the way it's
//! heard, and a sample the game stops or changes gets a new one. Without
//! OpenAL Soft the runtime's own mix plays them in stereo, with no reverb.
//!
//! Estimates, to compare with the original: volumes 0..127 are taken as
//! linear, distance falloff is min/distance beyond the minimum distance and
//! silence beyond the maximum, and "right" is up × forward (Miles' left-handed
//! coordinates). `MASTER_LEVEL` keeps the sum of many samples from clipping.
//! Of the software providers' reverb: the EAX environments' parameters stand
//! for Miles' own reverb, the engine's levels taken as linear.
//!
//! The EAX and EAX 2 providers drove a card through DirectSound's EAX property
//! sets; their room and each sample's way into it follow OpenAL Soft's own EAX
//! (`recomp_audio3d::eax`, the shared reference since 2026-12-12, as DSOAL
//! plays them on Windows): `room_for` and `room_send`. Positions and distances
//! reach Miles in meters (the engine scales its units by 0.01905, 0x4d5e98 in
//! `fakk2.exe` 1.02), DirectSound's rolloff stays 1.

use crate::cpu::{Cpu, GuestFn};
use recomp_audio3d::eax::Eax1;
use recomp_audio3d::{direction, right_of, Layout, Playback, Quality, Renderer, Room, Stream, ROOMS};
use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::sync::Arc;

/// The handle `LoadLibrary` gives for `mss32.dll`. Never read as memory.
pub const MODULE: u32 = 0x7e10_0000;
const MIX_RATE: f64 = 44_100.0;
const MASTER_LEVEL: f32 = 0.6;
/// What a sample OpenAL places for headphones is given against its level, so
/// that it's about as loud as in stereo: OpenAL Soft's HRTF is about 2.6 dB
/// quieter. Four speakers match without (the speaker modes' test measures
/// both). Behind the listener, the matrix encoding is up to 3 dB louder, as
/// the two rear speakers' sound adds up in each channel.
const HEADPHONES_LEVEL: f32 = 1.35;
const LISTENER: u32 = 0x7f00_0001;
/// The handle of the first of `DRIVERS`; the others follow it.
const FIRST_PROVIDER: u32 = 0x7f00_0100;
/// The engine opens a second, software provider below 32.
const MAX_SAMPLES: u32 = 64;
const FIRST_SAMPLE: u32 = 0x7f01_0000;
const SMP_FREE: u32 = 1;
const SMP_DONE: u32 = 2;
const SMP_PLAYING: u32 = 4;
const SMP_STOPPED: u32 = 8;

#[derive(Clone)]
struct Sound {
    /// Interleaved, at `rate`.
    samples: Arc<Vec<f32>>,
    channels: usize,
    rate: f64,
}

impl Sound {
    fn frames(&self) -> usize {
        self.samples.len() / self.channels.max(1)
    }
}

/// A 3D provider of the original, by what it does with the reverb.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Driver {
    /// `s_milesdriver software`: the engine gives each sample its level in the
    /// room as the preference "Effect volume".
    #[default]
    Software,
    /// `dolby`, from the console: as software, always in matrix surround.
    Dolby,
    /// `eax`: the engine sets the room's level for all samples ("EAX effect
    /// volume") and leaves each sample's share to its distance.
    Eax,
    /// `eax2`: the engine sets each sample's level into the room.
    Eax2,
    /// `a3d`: no reverb.
    A3d,
}

/// The providers as they're enumerated. The engine takes the one whose name
/// starts with what it looks for, so these are the names of the original's
/// provider files.
const DRIVERS: [(Driver, &str); 5] = [
    (Driver::Software, "Miles Fast 2D Positional Audio"),
    (Driver::Dolby, "Dolby Surround"),
    (Driver::Eax, "Creative Labs EAX (TM)"),
    (Driver::Eax2, "Creative Labs EAX 2 (TM)"),
    (Driver::A3d, "Aureal A3D Interactive (TM)"),
];

fn driver_of(provider: u32) -> Option<(Driver, &'static str)> {
    DRIVERS.get(provider.wrapping_sub(FIRST_PROVIDER) as usize).copied()
}

/// What the 3D samples are rendered for, by the driver and the game's speaker
/// setting (`s_speaker_type`: 0 *Normal*, 1 *Headphones*, 2 from the console
/// only, 3 the menu's *Surround*, 4 its *Quad*). The original's providers
/// took 3 as four speakers and had no case for 4; the port plays four for both,
/// and gives every driver headphones and four speakers (`docs/sound-modes.md`).
fn layout_for(driver: Driver, speakers: u32) -> Layout {
    match (driver, speakers) {
        (Driver::Dolby, _) | (_, 2) => Layout::Matrix,
        (_, 1) => Layout::Headphones,
        (_, 3 | 4) => Layout::Quad,
        // A3D cards placed sounds for two speakers or headphones themselves.
        (Driver::A3d, _) => Layout::Headphones,
        _ => Layout::Stereo,
    }
}

#[derive(Clone)]
struct Sample {
    sound: Option<Sound>,
    status: u32,
    /// In frames of the sound.
    position: f64,
    /// Plays left: 0 for ever.
    loops: u32,
    /// Where a loop starts again and where it ends, in frames
    /// (`AIL_set_sample_loop_block`; the end is `None` for the sound's end).
    loop_start: f64,
    loop_end: Option<f64>,
    volume: f32,
    pan: f32,
    three_d: bool,
    place: [f32; 3],
    /// Full volume up to `near`, silent beyond `far`.
    near: f32,
    far: f32,
    /// Its level into the room, as the provider was last told: the software
    /// providers' "Effect volume", or EAX 2's effects level.
    reverb: Option<f32>,
}

impl Default for Sample {
    fn default() -> Sample {
        Sample { sound: None, status: SMP_DONE, position: 0.0, loops: 1, loop_start: 0.0, loop_end: None, volume: 1.0, pan: 0.5, three_d: false, place: [0.0; 3], near: 1.0, far: 1.0e9, reverb: None }
    }
}

/// The renderer of 3D samples, opened when the first one plays.
#[derive(Default)]
enum Spatial {
    #[default]
    Unopened,
    OpenAl(Renderer),
    /// OpenAL Soft couldn't be used: the runtime's own mix plays them.
    Plain,
}

/// A 3D sample's stream in the renderer.
struct Voice {
    stream: Stream,
    /// The stream into the room, once the sample has had a level there.
    room: Option<Stream>,
    /// The sound and loop the stream plays, and the sample's loop count and
    /// position as the last block left them: a sample that differs has been
    /// changed by the game, and gets a new stream.
    sound: Arc<Vec<f32>>,
    span: (usize, usize),
    loops: u32,
    at: f64,
}

impl Voice {
    fn follows(&self, sample: &Sample) -> bool {
        (sample.position, sample.loops, whole_span(sample)) == (self.at, self.loops, self.span) && sample.sound.as_ref().is_some_and(|sound| Arc::ptr_eq(&sound.samples, &self.sound))
    }
}

/// `loop_span` of a sample's sound, in whole frames.
fn whole_span(sample: &Sample) -> (usize, usize) {
    let frames = sample.sound.as_ref().map_or(0, Sound::frames);
    let (start, end) = loop_span(sample, frames as f64);
    (start as usize, end as usize)
}

pub struct Miles {
    samples: HashMap<u32, Sample>,
    spatial: Spatial,
    voices: HashMap<u32, Voice>,
    /// The loudest left, right, rear left and rear right of the 3D samples'
    /// mix since the last `audio` script step.
    peaks_3d: [f32; 4],
    /// The highest level a sample went into the room with, since then.
    peak_room: f32,
    /// The open 3D provider.
    driver: Driver,
    /// The speaker setting it was last told (`AIL_set_3D_speaker_type`).
    speakers: u32,
    /// The layout the renderer was opened for, which a renderer that couldn't
    /// be had differs from.
    rendered_for: Layout,
    /// The wave output's format, which the whole mix is brought down to: the
    /// front pair's, and the rear pair's.
    quality: [Quality; 2],
    /// The EAX environment the game set; none until it sets one, which it
    /// doesn't with the reverb off.
    room: Option<usize>,
    /// The room the renderer has.
    renderer_room: Option<Room>,
    /// The EAX provider's "EAX effect volume", EAX 1.0's volume: the level of
    /// the room's late reverb.
    eax_volume: f32,
    next: u32,
    listener: [f32; 3],
    forward: [f32; 3],
    up: [f32; 3],
    master: f32,
    cache: HashMap<(u32, u32, u64), Sound>,
    /// The guest's copies of the texts it asks for.
    error_text: u32,
    provider_names: [u32; DRIVERS.len()],
}

impl Default for Miles {
    fn default() -> Miles {
        Miles {
            samples: HashMap::new(),
            spatial: Spatial::Unopened,
            voices: HashMap::new(),
            peaks_3d: [0.0; 4],
            peak_room: 0.0,
            driver: Driver::Software,
            speakers: 0,
            rendered_for: Layout::Stereo,
            quality: Default::default(),
            room: None,
            renderer_room: None,
            eax_volume: 0.0,
            next: FIRST_SAMPLE,
            listener: [0.0; 3],
            forward: [0.0, 0.0, 1.0],
            up: [0.0, 1.0, 0.0],
            master: 1.0,
            cache: HashMap::new(),
            error_text: 0,
            provider_names: [0; DRIVERS.len()],
        }
    }
}

impl Miles {
    /// What the 3D samples are rendered for now.
    fn layout(&self) -> Layout {
        layout_for(self.driver, self.speakers)
    }

    /// The channels the finished mix has: front left and right, and with four
    /// speakers the rear pair.
    pub fn channels(&self) -> u32 {
        self.layout().channels() as u32
    }

    fn set_speakers(&mut self, speakers: u32) {
        if speakers != self.speakers {
            println!("mss32: speaker type {speakers}");
            self.speakers = speakers;
        }
    }

    /// `AIL_waveOutOpen`'s format.
    fn set_quality(&mut self, rate: u32, bits: u32) {
        self.quality = [Quality::new(rate, bits), Quality::new(rate, bits)];
    }

    /// Brings a block of the finished mix, its front and its rear pair, down to
    /// the wave output's format.
    pub fn bring_down(&mut self, front: &mut [f32], rear: &mut [f32]) {
        self.quality[0].apply(front);
        self.quality[1].apply(rear);
    }

    /// A provider is opened or closed: no room, as in a fresh one.
    fn set_provider(&mut self, driver: Driver) {
        self.driver = driver;
        self.room = None;
        self.eax_volume = 0.0;
    }

    /// `AIL_set_3D_room_type`: the EAX environment, which the EAX provider
    /// starts at that environment's EAX 1.0 volume. The engine then reads that
    /// volume back and sets it times the zone's level (0x45d3d0 in `fakk2.exe`
    /// 1.02). OpenAL Soft keeps the volume when only the environment is set
    /// (`reverb.cpp`, `DSPROPERTY_EAX_ENVIRONMENT`), which would make each room
    /// change quieter than the last; the port starts each room at its preset,
    /// as `docs/sound-modes.md` explains.
    fn set_room(&mut self, room: u32) {
        let room = room as usize;
        if let Some(preset) = Eax1::preset(room) {
            if self.room != Some(room) {
                println!("mss32: room {room} ({:?})", self.driver);
            }
            self.room = Some(room);
            self.eax_volume = preset.volume;
        }
    }

    /// The room the renderer plays, by the provider. The software providers'
    /// reverb is the environment at full level, each sample's way into it
    /// gives the level. EAX: OpenAL Soft's EAX 1.0 room, the environment's
    /// preset with the volume as its late reverb's level. EAX 2: its
    /// environment as a whole, its own level (lRoom) included, as setting an
    /// EAX 2.0 environment resets every property to the preset.
    fn room_for(&self) -> Option<Room> {
        let room = self.room?;
        match self.driver {
            Driver::Eax => Eax1 { volume: self.eax_volume, ..Eax1::preset(room)? }.room(),
            Driver::Eax2 => ROOMS.get(room).copied(),
            Driver::Software | Driver::Dolby | Driver::A3d => ROOMS.get(room).map(|room| Room { gain: 1.0, ..*room }),
        }
    }

    /// `AIL_set_3D_sample_effects_level`. Only EAX 2 is told a level this way:
    /// the EAX provider always gets -1, "by distance". EAX 2's provider takes
    /// -1 as 1, and a level of 0.0001 or less as silence.
    fn set_effects_level(&mut self, handle: u32, level: f32) {
        if self.driver != Driver::Eax2 {
            return;
        }
        let level = if (level + 1.0).abs() < 1e-3 { 1.0 } else if level > 1e-4 { level.min(1.0) } else { 0.0 };
        self.samples.entry(handle).or_default().reverb = Some(level);
    }

    /// `AIL_set_3D_sample_preference` "Effect volume", the software providers'
    /// level of a sample in the room.
    fn set_effect_volume(&mut self, handle: u32, volume: f32) {
        if matches!(self.driver, Driver::Software | Driver::Dolby) {
            self.samples.entry(handle).or_default().reverb = Some(volume.clamp(0.0, 1.0));
        }
    }
}

pub fn is_miles(name: &str) -> bool {
    let file = name.rsplit(['\\', '/']).next().unwrap_or(name).to_lowercase();
    file == "mss32" || file == "mss32.dll"
}

/// GetProcAddress on `MODULE`.
pub fn proc_address(cpu: &mut Cpu, name: &str) -> u32 {
    let function = find(name);
    if function.is_none() {
        println!("mss32: no {name}");
    }
    cpu.thunk(&format!("mss32.dll!{name}"), function)
}

fn sample(cpu: &mut Cpu, handle: u32) -> &mut Sample {
    cpu.host.miles.samples.entry(handle).or_default()
}

fn allocate(cpu: &mut Cpu, three_d: bool) -> u32 {
    let miles = &mut cpu.host.miles;
    let handle = miles.next;
    miles.next += 1;
    miles.samples.insert(handle, Sample { three_d, status: SMP_DONE, ..Sample::default() });
    handle
}

fn text(cpu: &mut Cpu, keep: fn(&mut Miles) -> &mut u32, value: &str) -> u32 {
    let at = *keep(&mut cpu.host.miles);
    if at != 0 {
        return at;
    }
    let at = cpu.allocate(value.len() as u32 + 1);
    cpu.write_string(at, value);
    *keep(&mut cpu.host.miles) = at;
    at
}

/// `AIL_enumerate_3D_providers`: writes the next provider's handle and name,
/// and moves `next` past it; 0 after the last.
fn enumerate_providers(cpu: &mut Cpu) -> u32 {
    let (next, provider, name) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
    let index = cpu.r32(next) as usize;
    let Some(&(_, text)) = DRIVERS.get(index) else { return 0 };
    let mut at = cpu.host.miles.provider_names[index];
    if at == 0 {
        at = cpu.allocate(text.len() as u32 + 1);
        cpu.write_string(at, text);
        cpu.host.miles.provider_names[index] = at;
    }
    cpu.w32(next, index as u32 + 1);
    cpu.w32(provider, FIRST_PROVIDER + index as u32);
    cpu.w32(name, at);
    1
}

fn f32_arg(cpu: &Cpu, index: u32) -> f32 {
    f32::from_bits(cpu.arg(index))
}

/// A sound from a file image in guest memory: WAV, or else MP3.
fn load(cpu: &mut Cpu, at: u32, size: Option<u32>) -> Option<Sound> {
    if at == 0 {
        return None;
    }
    let is_wav = cpu.bytes(at, 4) == b"RIFF";
    let size = match size {
        Some(size) => size,
        None if is_wav => cpu.r32(at + 4).saturating_add(8),
        None => return None,
    };
    let head = cpu.bytes(at, size.min(64));
    let key = (at, size, head.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, &byte| (hash ^ byte as u64).wrapping_mul(0x100_0000_01b3)));
    if let Some(sound) = cpu.host.miles.cache.get(&key) {
        return Some(sound.clone());
    }
    let bytes = cpu.bytes(at, size).to_vec();
    // The game's music is MP3 inside a WAV wrapper (format 0x55).
    let sound = if is_wav {
        decode_wav(&bytes).or_else(|| wav_mp3(&bytes).and_then(decode_mp3))
    } else {
        decode_mp3(bytes)
    };
    if sound.is_none() {
        println!("mss32: can't decode a {size}-byte sound at {at:#x}");
    }
    let sound = sound?;
    cpu.host.miles.cache.insert(key, sound.clone());
    Some(sound)
}

pub(crate) fn decode_wav(data: &[u8]) -> Option<Sound> {
    let u16_at = |at: usize| -> Option<u16> { Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?)) };
    let u32_at = |at: usize| -> Option<u32> { Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?)) };
    if data.get(0..4)? != b"RIFF" || data.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut channels, mut rate, mut bits, mut body) = (0usize, 0u32, 0u16, None);
    let mut at = 12;
    while at + 8 <= data.len() {
        let size = u32_at(at + 4)? as usize;
        let start = at + 8;
        match &data[at..at + 4] {
            b"fmt " => {
                const PCM: u16 = 1;
                if u16_at(start)? != PCM {
                    return None;
                }
                channels = u16_at(start + 2)? as usize;
                rate = u32_at(start + 4)?;
                bits = u16_at(start + 14)?;
            }
            b"data" => body = Some(&data[start..(start + size).min(data.len())]),
            _ => {}
        }
        at = start + size + (size & 1);
    }
    let body = body?;
    if channels == 0 || rate == 0 {
        return None;
    }
    let samples: Vec<f32> = match bits {
        8 => body.iter().map(|&b| (b as f32 - 128.0) / 128.0).collect(),
        16 => body.chunks_exact(2).map(|p| i16::from_le_bytes([p[0], p[1]]) as f32 / 32768.0).collect(),
        _ => return None,
    };
    Some(Sound { samples: Arc::new(samples), channels, rate: rate as f64 })
}

/// The MP3 stream of a WAV file whose format is MPEG Layer 3 (0x55).
fn wav_mp3(data: &[u8]) -> Option<Vec<u8>> {
    const MPEG_LAYER_3: u16 = 0x55;
    if data.get(0..4)? != b"RIFF" || data.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut format, mut at) = (0u16, 12);
    while at + 8 <= data.len() {
        let size = u32::from_le_bytes(data[at + 4..at + 8].try_into().ok()?) as usize;
        let start = at + 8;
        match &data[at..at + 4] {
            b"fmt " => format = u16::from_le_bytes(data.get(start..start + 2)?.try_into().ok()?),
            b"data" if format == MPEG_LAYER_3 => return Some(data[start..(start + size).min(data.len())].to_vec()),
            _ => {}
        }
        at = start + size + (size & 1);
    }
    None
}

fn decode_mp3(bytes: Vec<u8>) -> Option<Sound> {
    use symphonia::core::audio::SampleBuffer;
    use symphonia::core::codecs::DecoderOptions;
    use symphonia::core::errors::Error;
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia::core::probe::Hint;
    let stream = MediaSourceStream::new(Box::new(std::io::Cursor::new(bytes)), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mp3");
    let probed = symphonia::default::get_probe().format(&hint, stream, &FormatOptions::default(), &MetadataOptions::default()).ok()?;
    let mut format = probed.format;
    let track = format.default_track()?;
    let id = track.id;
    let mut decoder = symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default()).ok()?;
    let mut samples = Vec::new();
    let (mut channels, mut rate) = (track.codec_params.channels.map_or(0, |c| c.count()), track.codec_params.sample_rate.unwrap_or(0));
    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(_) => break,
        };
        if packet.track_id() != id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(decoded) => {
                let spec = *decoded.spec();
                channels = spec.channels.count();
                rate = spec.rate;
                let mut buffer = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
                buffer.copy_interleaved_ref(decoded);
                samples.extend_from_slice(buffer.samples());
            }
            Err(Error::DecodeError(_)) => continue,
            Err(_) => break,
        }
    }
    if channels == 0 || rate == 0 || samples.is_empty() {
        return None;
    }
    Some(Sound { samples: Arc::new(samples), channels, rate: rate as f64 })
}

fn start(cpu: &mut Cpu, handle: u32) -> u32 {
    let sample = sample(cpu, handle);
    if sample.sound.is_some() {
        sample.position = 0.0;
        sample.status = SMP_PLAYING;
    }
    0
}

/// Plays a loaded sample from its current position, as Miles' resume does
/// for a stopped sample and for one just set up: the engine starts its music
/// this way (`AIL_set_named_sample_file`, a position, then resume), never
/// with `AIL_start_sample`.
fn resume(cpu: &mut Cpu, handle: u32) -> u32 {
    let sample = sample(cpu, handle);
    if sample.sound.is_some() && (sample.status == SMP_STOPPED || sample.status == SMP_DONE) {
        sample.status = SMP_PLAYING;
    }
    0
}

fn set_status(cpu: &mut Cpu, handle: u32, from: u32, to: u32) -> u32 {
    let sample = sample(cpu, handle);
    if sample.status == from {
        sample.status = to;
    }
    0
}

/// Gains for the left and right channel of a sample now.
fn gains(miles: &Miles, sample: &Sample) -> (f32, f32) {
    let level = sample.volume * miles.master * MASTER_LEVEL;
    if !sample.three_d {
        let pan = sample.pan.clamp(0.0, 1.0);
        return (level * (2.0 * (1.0 - pan)).min(1.0), level * (2.0 * pan).min(1.0));
    }
    let (to, distance, falloff) = heard(miles, sample);
    if falloff == 0.0 {
        return (0.0, 0.0);
    }
    let right = right_of(miles.forward, miles.up);
    let length = (right[0] * right[0] + right[1] * right[1] + right[2] * right[2]).sqrt().max(1e-6);
    let side = if distance > 1e-3 { (to[0] * right[0] + to[1] * right[1] + to[2] * right[2]) / (distance * length) } else { 0.0 };
    // Fully to one side keeps a third on the other, as a 2D positional mix did.
    let pan = 0.5 + side.clamp(-1.0, 1.0) * 0.5;
    let level = level * falloff;
    let left = (1.0 - pan * 2.0 / 3.0).min(1.0) * level;
    let right = (1.0 - (1.0 - pan) * 2.0 / 3.0).min(1.0) * level;
    (left, right)
}

/// Where a 3D sample is from the listener, how far, and what's left of its
/// level at that distance.
fn heard(miles: &Miles, sample: &Sample) -> ([f32; 3], f32, f32) {
    let to = [0, 1, 2].map(|i| sample.place[i] - miles.listener[i]);
    let distance = (to[0] * to[0] + to[1] * to[1] + to[2] * to[2]).sqrt();
    let falloff = if distance > sample.far {
        0.0
    } else if distance <= sample.near {
        1.0
    } else {
        sample.near / distance
    };
    (to, distance, falloff)
}

/// A 3D sample's level into the room now, and that of its high frequencies
/// relative to it. 0 without a room.
///
/// Software and Dolby: the engine's "Effect volume", falling off as the direct
/// sound does. EAX and EAX 2: OpenAL Soft's send for an EAX environment
/// (`recomp_audio3d::eax::room_send`: near full, taking on only the room's
/// initial decay over the meters beyond the minimum distance), times the
/// sample's effects level with EAX 2 (its buffer's Room and RoomHF, which
/// `Msseax2.m3d` sets from it); the EAX provider is always told -1, "by
/// distance". The room's own level is in the room (`room_for`), not here.
fn room_send(miles: &Miles, sample: &Sample) -> (f32, f32) {
    let Some(room) = miles.room.filter(|_| sample.three_d) else { return (0.0, 1.0) };
    let (_, distance, falloff) = heard(miles, sample);
    if falloff == 0.0 {
        return (0.0, 1.0);
    }
    let by_card = |decay_time: f32| recomp_audio3d::eax::room_send(falloff, (distance - sample.near).max(0.0), decay_time);
    let (level, hf) = match miles.driver {
        Driver::Software | Driver::Dolby => (sample.reverb.unwrap_or(0.0) * falloff, 1.0),
        Driver::Eax => (by_card(Eax1::preset(room).map_or(1.0, |preset| preset.decay_time)), 1.0),
        Driver::Eax2 => {
            let level = sample.reverb.unwrap_or(1.0);
            (level * by_card(ROOMS[room].decay_time), level)
        }
        Driver::A3d => (0.0, 1.0),
    };
    (level * sample.volume * miles.master * MASTER_LEVEL, hf)
}

/// How many playing samples last over 20 seconds (music), for the `audio` step.
pub fn playing_long(miles: &Miles) -> usize {
    miles.samples.values().filter(|s| s.status == SMP_PLAYING && s.sound.as_ref().is_some_and(|d| d.frames() as f64 / d.rate > 20.0)).count()
}

/// The frames a loop plays again, start to end, within a sound of `frames`;
/// the whole sound when the loop block is unset or empty.
fn loop_span(sample: &Sample, frames: f64) -> (f64, f64) {
    let end = sample.loop_end.unwrap_or(frames).min(frames);
    if sample.loop_start < end && end >= 1.0 { (sample.loop_start, end) } else { (0.0, frames) }
}

/// Bytes of one frame, as Miles counts positions and granularity for the
/// decoded 16-bit sound.
fn frame_bytes(sample: &Sample) -> f64 {
    2.0 * sample.sound.as_ref().map_or(1, |s| s.channels) as f64
}

/// `AIL_set_sample_loop_block`: byte offsets, an end of -1 for the sound's end.
fn set_loop_block(cpu: &mut Cpu) -> u32 {
    let (handle, start, end) = (cpu.arg(0), cpu.arg(1) as i32, cpu.arg(2) as i32);
    let sample = sample(cpu, handle);
    let bytes = frame_bytes(sample);
    sample.loop_start = start.max(0) as f64 / bytes;
    sample.loop_end = (end >= 0).then(|| end as f64 / bytes);
    0
}

/// A renderer for a layout; for plain stereo when that one can't be had.
fn open_renderer(layout: Layout) -> Spatial {
    match Renderer::open(layout) {
        Ok(renderer) => {
            crate::runlog::line(&format!("3D sound: OpenAL {}, {layout:?}", renderer.version()));
            Spatial::OpenAl(renderer)
        }
        Err(problem) if layout != Layout::Stereo => {
            crate::runlog::line(&format!("3D sound: {problem}; playing it in plain stereo"));
            open_renderer(Layout::Stereo)
        }
        Err(problem) => {
            crate::runlog::line(&format!("3D sound: {problem}; the runtime's own mix plays it"));
            Spatial::Plain
        }
    }
}

/// Closes every voice's streams.
fn close_voices(renderer: &mut Renderer, voices: &mut HashMap<u32, Voice>) {
    for (_, voice) in voices.drain() {
        renderer.close(voice.stream);
        if let Some(stream) = voice.room {
            renderer.close(stream);
        }
    }
}

/// Gives every playing 3D sample a stream in the renderer, as the sample is
/// before this block of the mix, and closes the others. A sample without one
/// (OpenAL Soft couldn't be used) is left to the runtime's own mix.
fn update_streams(miles: &mut Miles) {
    let layout = miles.layout();
    // The driver or the speaker setting changed: another renderer.
    if let Spatial::OpenAl(renderer) = &mut miles.spatial {
        if miles.rendered_for != layout {
            close_voices(renderer, &mut miles.voices);
            miles.spatial = Spatial::Unopened;
        }
    }
    let placed_by_direction = match &miles.spatial {
        Spatial::OpenAl(renderer) => renderer.layout() != Layout::Stereo,
        _ => layout != Layout::Stereo,
    };
    let playing: Vec<(u32, [f32; 2], [f32; 3], (f32, f32))> = miles
        .samples
        .iter()
        .filter(|(_, s)| s.three_d && s.status == SMP_PLAYING && s.sound.is_some())
        .map(|(handle, s)| {
            let (left, right) = gains(miles, s);
            let placed = if layout == Layout::Headphones { HEADPHONES_LEVEL } else { 1.0 };
            let level = s.volume * miles.master * MASTER_LEVEL * heard(miles, s).2 * placed;
            let gains = if placed_by_direction { [level; 2] } else { [left, right] };
            (*handle, gains, direction(heard(miles, s).0, miles.forward, miles.up), room_send(miles, s))
        })
        .collect();
    if matches!(miles.spatial, Spatial::Unopened) && !playing.is_empty() {
        miles.spatial = open_renderer(layout);
        (miles.rendered_for, miles.renderer_room) = (layout, None);
        // Plain stereo in its place takes other levels, from the next block.
        if matches!(&miles.spatial, Spatial::OpenAl(renderer) if renderer.layout() != layout) {
            return;
        }
    }
    let room = miles.room_for();
    let Spatial::OpenAl(renderer) = &mut miles.spatial else { return };
    let placed_by_direction = renderer.layout() != Layout::Stereo;
    if miles.renderer_room != room {
        if let Err(problem) = renderer.set_room(room.as_ref()) {
            println!("mss32: {problem}");
        }
        miles.renderer_room = room;
    }
    // A sample that stopped, ended, was released or was changed loses its
    // streams; resumed, it gets new ones from where it is.
    let samples = &miles.samples;
    miles.voices.retain(|handle, voice| {
        let follows = samples.get(handle).is_some_and(|sample| sample.status == SMP_PLAYING && voice.follows(sample));
        if !follows {
            renderer.close(voice.stream);
            if let Some(stream) = voice.room {
                renderer.close(stream);
            }
        }
        follows
    });
    for (handle, gains, direction, (send, hf)) in playing {
        let sample = &miles.samples[&handle];
        let Some(sound) = &sample.sound else { continue };
        let span = whole_span(sample);
        let playback = |gains| Playback { samples: sound.samples.clone(), channels: sound.channels, position: sample.position as usize, loops: sample.loops, span, gains };
        let voice = match miles.voices.entry(handle) {
            Entry::Occupied(voice) => {
                let voice = voice.into_mut();
                renderer.set_gains(voice.stream, gains);
                if placed_by_direction {
                    renderer.set_place(voice.stream, direction);
                }
                voice
            }
            Entry::Vacant(free) => {
                let stream = if placed_by_direction {
                    renderer.placed_stream(playback(gains), sound.rate as u32, direction)
                } else {
                    renderer.stream(playback(gains), sound.rate as u32)
                };
                match stream {
                    Ok(stream) => free.insert(Voice { stream, room: None, sound: sound.samples.clone(), span, loops: sample.loops, at: sample.position }),
                    Err(problem) => {
                        println!("mss32: {problem}");
                        continue;
                    }
                }
            }
        };
        miles.peak_room = miles.peak_room.max(send);
        match voice.room {
            Some(stream) => {
                renderer.set_gains(stream, [send; 2]);
                renderer.set_room_hf(stream, hf);
            }
            None if send > 0.0 => match renderer.room_stream(playback([send; 2]), sound.rate as u32, hf) {
                Ok(stream) => voice.room = Some(stream),
                Err(problem) => println!("mss32: {problem}"),
            },
            None => {}
        }
    }
}

/// Adds the renderer's next block to the mix: to its front pair, and with four
/// speakers to the rear pair too.
fn render_streams(miles: &mut Miles, front: &mut [f32], rear: &mut [f32]) {
    let Spatial::OpenAl(renderer) = &mut miles.spatial else { return };
    let channels = renderer.layout().channels();
    let mut rendered = vec![0.0; front.len() / 2 * channels];
    renderer.render(&mut rendered);
    for (at, frame) in rendered.chunks_exact(channels).enumerate() {
        for (channel, &value) in frame.iter().enumerate() {
            let pair = if channel < 2 { &mut *front } else { &mut *rear };
            pair[at * 2 + channel % 2] += value;
            miles.peaks_3d[channel] = miles.peaks_3d[channel].max(value.abs());
        }
    }
}

/// The 3D samples' loudest channels since the last call, what plays them, the
/// layout, the provider and its room, for the `audio` step.
pub fn report_3d(miles: &mut Miles) -> String {
    let [left, right, rear_left, rear_right] = std::mem::take(&mut miles.peaks_3d);
    let into_room = std::mem::take(&mut miles.peak_room);
    let (driver, layout) = (miles.driver, miles.layout());
    let room = miles.room.map_or("no room".to_string(), |room| format!("room {room}, into it {into_room:.3}"));
    let output = format!("output {} Hz {}-bit", miles.quality[0].rate(), miles.quality[0].bits());
    match &miles.spatial {
        Spatial::Unopened => format!("no 3D sound yet, {layout:?}, {driver:?}, {room}, {output}"),
        Spatial::OpenAl(renderer) => {
            let rear = if renderer.layout() == Layout::Quad { format!(", rear left {rear_left:.3} right {rear_right:.3}") } else { String::new() };
            format!("3D left {left:.3} right {right:.3}{rear} (OpenAL Soft, {:?}), {driver:?}, {room}, {output}", renderer.layout())
        }
        Spatial::Plain => format!("3D in the runtime's own mix, {layout:?}, {driver:?}, {room}, {output}"),
    }
}

/// One channel of a sample's sound where it is now, read between frames (the
/// shared rule, `recomp_host::sound::between`: the nearest frame mirrors a
/// low-rate sound around its own rate, Drakan's cave whine). After a loop's end
/// comes its start while it still loops; after the sound's end, silence.
fn sound_between(sound: &Sound, sample: &Sample, channel: usize, (start, end): (f64, f64)) -> f32 {
    let frames = sound.frames();
    let (start, end) = (start as usize, end.ceil() as usize);
    let looping = sample.loops != 1;
    let read = |frame: u32| {
        let frame = frame as usize;
        let frame = if looping && frame >= end && end > start { start + (frame - end) % (end - start) } else { frame };
        if frame < frames { sound.samples[frame * sound.channels + channel] } else { 0.0 }
    };
    // Every frame past the end goes through `read`, which knows the loop.
    recomp_host::sound::between(read, sample.position, f64::MAX, false)
}

/// Adds every playing sample to the mix, stereo at 44100 Hz: `front`, and
/// `rear`, as long, which only 3D samples with four speakers add to.
pub fn mix(miles: &mut Miles, front: &mut [f32], rear: &mut [f32], peak: &mut f32) {
    // The streams give this block before the samples are moved past it.
    update_streams(miles);
    render_streams(miles, front, rear);
    let handles: Vec<u32> = miles.samples.iter().filter(|(_, s)| s.status == SMP_PLAYING).map(|(h, _)| *h).collect();
    for handle in handles {
        let mut sample = miles.samples[&handle].clone();
        let Some(sound) = sample.sound.clone() else { continue };
        let streamed = miles.voices.contains_key(&handle);
        let (left_gain, right_gain) = gains(miles, &sample);
        let frames = sound.frames() as f64;
        let step = sound.rate / MIX_RATE;
        let last = sound.channels - 1;
        let (start, end) = loop_span(&sample, frames);
        for output in front.chunks_exact_mut(2) {
            if sample.loops != 1 && sample.position >= end {
                if sample.loops > 1 {
                    sample.loops -= 1;
                }
                sample.position = (start + sample.position - end).min(end - 1.0).max(0.0);
            }
            if sample.position >= frames {
                sample.status = SMP_DONE;
                break;
            }
            let (left, right) = (sound_between(&sound, &sample, 0, (start, end)), sound_between(&sound, &sample, last, (start, end)));
            if !streamed {
                output[0] += left * left_gain;
                output[1] += right * right_gain;
            }
            *peak = peak.max(left.abs());
            sample.position += step;
        }
        // Where the stream has to be at the next block, unless the game
        // changes the sample.
        if let Some(voice) = miles.voices.get_mut(&handle) {
            (voice.at, voice.loops) = (sample.position, sample.loops);
        }
        miles.samples.insert(handle, sample);
    }
}

fn find(name: &str) -> Option<GuestFn> {
    super::table! { name;
        "_AIL_startup@0" 0 |_cpu| { 1 }
        "_AIL_shutdown@0" 0 |cpu| { cpu.host.miles.samples.clear(); cpu.host.miles.set_provider(Driver::Software); 0 }
        "_AIL_set_preference@8" 2 |_cpu| { 0 }
        "_AIL_last_error@0" 0 |cpu| { text(cpu, |m| &mut m.error_text, "") }
        "_AIL_waveOutOpen@16" 4 |cpu| {
            const DRIVER: u32 = 0x7f00_0010;
            let (driver, wave, format) = (cpu.arg(0), cpu.arg(1), cpu.arg(3));
            if driver != 0 { cpu.w32(driver, DRIVER); }
            if wave != 0 { cpu.w32(wave, 0); }
            if format != 0 {
                // A WAVEFORMATEX: the rate and the bits.
                let quality = Quality::new(cpu.r32(format + 4), cpu.r16(format + 14) as u32);
                println!("sound output: {} Hz, {}-bit", quality.rate(), quality.bits());
                cpu.host.miles.set_quality(quality.rate(), quality.bits());
            }
            super::audio::open_device(cpu);
            0
        }
        "_AIL_waveOutClose@4" 1 |_cpu| { 0 }
        "_AIL_digital_configuration@16" 4 |cpu| {
            let (rate, format, text) = (cpu.arg(1), cpu.arg(2), cpu.arg(3));
            let (hz, bits) = (cpu.host.miles.quality[0].rate(), cpu.host.miles.quality[0].bits());
            if rate != 0 { cpu.w32(rate, hz); }
            // Miles' DIG_F_STEREO_8 or DIG_F_STEREO_16.
            if format != 0 { cpu.w32(format, if bits == 8 { 2 } else { 3 }); }
            if text != 0 { cpu.write_string(text, "Device: SDL"); }
            0
        }
        "_AIL_set_digital_master_volume@8" 2 |cpu| { cpu.host.miles.master = cpu.arg(1).min(127) as f32 / 127.0; 0 }
        "_AIL_digital_CPU_percent@4" 1 |_cpu| { 0 }
        "_AIL_digital_handle_release@4" 1 |_cpu| { 1 }
        "_AIL_digital_handle_reacquire@4" 1 |_cpu| { 1 }
        "_AIL_active_sample_count@4" 1 |cpu| { cpu.host.miles.samples.values().filter(|s| s.status == SMP_PLAYING).count() as u32 }

        "_AIL_allocate_sample_handle@4" 1 |cpu| { allocate(cpu, false) }
        "_AIL_release_sample_handle@4" 1 |cpu| { let handle = cpu.arg(0); cpu.host.miles.samples.remove(&handle); 0 }
        "_AIL_init_sample@4" 1 |cpu| { let handle = cpu.arg(0); *sample(cpu, handle) = Sample::default(); 0 }
        "_AIL_set_named_sample_file@20" 5 |cpu| {
            let (handle, image, size) = (cpu.arg(0), cpu.arg(2), cpu.arg(3));
            let sound = load(cpu, image, Some(size));
            let ok = sound.is_some();
            let sample = sample(cpu, handle);
            sample.sound = sound;
            sample.position = 0.0;
            (sample.loop_start, sample.loop_end) = (0.0, None);
            sample.status = SMP_DONE;
            ok as u32
        }
        "_AIL_start_sample@4" 1 |cpu| { let handle = cpu.arg(0); start(cpu, handle) }
        "_AIL_stop_sample@4" 1 |cpu| { let handle = cpu.arg(0); set_status(cpu, handle, SMP_PLAYING, SMP_STOPPED) }
        "_AIL_resume_sample@4" 1 |cpu| { let handle = cpu.arg(0); resume(cpu, handle) }
        "_AIL_end_sample@4" 1 |cpu| { let handle = cpu.arg(0); sample(cpu, handle).status = SMP_DONE; 0 }
        "_AIL_sample_status@4" 1 |cpu| { let handle = cpu.arg(0); cpu.host.miles.samples.get(&handle).map_or(SMP_FREE, |s| s.status) }
        "_AIL_set_sample_loop_count@8" 2 |cpu| { let (handle, count) = (cpu.arg(0), cpu.arg(1)); sample(cpu, handle).loops = count; 0 }
        "_AIL_set_sample_loop_block@12" 3 |cpu| { set_loop_block(cpu) }
        "_AIL_set_sample_volume@8" 2 |cpu| { let (handle, volume) = (cpu.arg(0), cpu.arg(1)); sample(cpu, handle).volume = volume.min(127) as f32 / 127.0; 0 }
        "_AIL_set_sample_pan@8" 2 |cpu| { let (handle, pan) = (cpu.arg(0), cpu.arg(1)); sample(cpu, handle).pan = pan.min(127) as f32 / 127.0; 0 }
        "_AIL_sample_playback_rate@4" 1 |cpu| { let handle = cpu.arg(0); sample(cpu, handle).sound.as_ref().map_or(22_050, |s| s.rate as u32) }
        // Bytes of a frame. The engine starts its music at playback rate ×
        // granularity × 0.063 bytes: 63 ms in, which it then loops from.
        "_AIL_sample_granularity@4" 1 |cpu| { let handle = cpu.arg(0); frame_bytes(sample(cpu, handle)) as u32 }
        "_AIL_set_sample_position@8" 2 |cpu| {
            let (handle, bytes) = (cpu.arg(0), cpu.arg(1));
            let sample = sample(cpu, handle);
            // Bytes of the decoded 16-bit sound, matching the granularity.
            sample.position = bytes as f64 / frame_bytes(sample);
            0
        }
        "_AIL_sample_ms_position@12" 3 |cpu| {
            let (handle, total, current) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
            let sample = sample(cpu, handle).clone();
            let (length, now) = sample.sound.as_ref().map_or((0, 0), |s| ((s.frames() as f64 * 1000.0 / s.rate) as u32, (sample.position * 1000.0 / s.rate) as u32));
            if total != 0 { cpu.w32(total, length); }
            if current != 0 { cpu.w32(current, now); }
            0
        }
        "_AIL_set_sample_ms_position@8" 2 |cpu| {
            let (handle, ms) = (cpu.arg(0), cpu.arg(1));
            let sample = sample(cpu, handle);
            let rate = sample.sound.as_ref().map_or(22_050.0, |s| s.rate);
            sample.position = ms as f64 * rate / 1000.0;
            0
        }

        "_AIL_enumerate_3D_providers@12" 3 |cpu| { enumerate_providers(cpu) }
        "_AIL_open_3D_provider@4" 1 |cpu| {
            let Some((driver, name)) = driver_of(cpu.arg(0)) else { return 1 };
            crate::runlog::line(&format!("3D sound driver: {name}"));
            cpu.host.miles.set_provider(driver);
            0
        }
        "_AIL_close_3D_provider@4" 1 |cpu| { cpu.host.miles.set_provider(Driver::Software); 0 }
        "_AIL_3D_provider_attribute@12" 3 |cpu| {
            let (name, value) = (cpu.string(cpu.arg(1)), cpu.arg(2));
            if value != 0 {
                let answer = match name.as_str() {
                    "Maximum supported samples" => MAX_SAMPLES,
                    "EAX effect volume" => cpu.host.miles.eax_volume.to_bits(),
                    _ => 0,
                };
                cpu.w32(value, answer);
            }
            0
        }
        "_AIL_set_3D_provider_preference@12" 3 |cpu| {
            let (name, value) = (cpu.string(cpu.arg(1)), cpu.arg(2));
            if value != 0 && name == "EAX effect volume" {
                cpu.host.miles.eax_volume = f32::from_bits(cpu.r32(value)).clamp(0.0, 1.0);
            }
            0
        }
        "_AIL_set_3D_speaker_type@8" 2 |cpu| { let speakers = cpu.arg(1); cpu.host.miles.set_speakers(speakers); 0 }
        "_AIL_set_3D_room_type@8" 2 |cpu| { let room = cpu.arg(1); cpu.host.miles.set_room(room); 0 }
        "_AIL_open_3D_listener@4" 1 |_cpu| { LISTENER }
        "_AIL_close_3D_listener@4" 1 |_cpu| { 0 }
        "_AIL_allocate_3D_sample_handle@4" 1 |cpu| { allocate(cpu, true) }
        "_AIL_release_3D_sample_handle@4" 1 |cpu| { let handle = cpu.arg(0); cpu.host.miles.samples.remove(&handle); 0 }
        "_AIL_set_3D_sample_file@8" 2 |cpu| {
            let (handle, image) = (cpu.arg(0), cpu.arg(1));
            let sound = load(cpu, image, None);
            let ok = sound.is_some();
            let sample = sample(cpu, handle);
            sample.sound = sound;
            sample.position = 0.0;
            (sample.loop_start, sample.loop_end) = (0.0, None);
            sample.status = SMP_DONE;
            sample.loops = 1;
            ok as u32
        }
        "_AIL_start_3D_sample@4" 1 |cpu| { let handle = cpu.arg(0); start(cpu, handle) }
        "_AIL_stop_3D_sample@4" 1 |cpu| { let handle = cpu.arg(0); set_status(cpu, handle, SMP_PLAYING, SMP_STOPPED) }
        "_AIL_resume_3D_sample@4" 1 |cpu| { let handle = cpu.arg(0); resume(cpu, handle) }
        "_AIL_end_3D_sample@4" 1 |cpu| { let handle = cpu.arg(0); sample(cpu, handle).status = SMP_DONE; 0 }
        "_AIL_3D_sample_status@4" 1 |cpu| { let handle = cpu.arg(0); cpu.host.miles.samples.get(&handle).map_or(SMP_FREE, |s| s.status) }
        "_AIL_set_3D_sample_volume@8" 2 |cpu| { let (handle, volume) = (cpu.arg(0), cpu.arg(1)); sample(cpu, handle).volume = volume.min(127) as f32 / 127.0; 0 }
        "_AIL_set_3D_sample_loop_count@8" 2 |cpu| { let (handle, count) = (cpu.arg(0), cpu.arg(1)); sample(cpu, handle).loops = count; 0 }
        "_AIL_set_3D_sample_loop_block@12" 3 |cpu| { set_loop_block(cpu) }
        "_AIL_set_3D_sample_offset@8" 2 |cpu| {
            let (handle, bytes) = (cpu.arg(0), cpu.arg(1));
            let sample = sample(cpu, handle);
            let channels = sample.sound.as_ref().map_or(1, |s| s.channels) as f64;
            sample.position = bytes as f64 / (2.0 * channels);
            0
        }
        "_AIL_3D_sample_length@4" 1 |cpu| { let handle = cpu.arg(0); sample(cpu, handle).sound.as_ref().map_or(0, |s| (s.samples.len() * 2) as u32) }
        "_AIL_set_3D_sample_distances@12" 3 |cpu| {
            let (handle, far, near) = (cpu.arg(0), f32_arg(cpu, 1), f32_arg(cpu, 2));
            let sample = sample(cpu, handle);
            sample.far = far;
            sample.near = near.max(1e-3);
            0
        }
        "_AIL_set_3D_sample_effects_level@8" 2 |cpu| { let (handle, level) = (cpu.arg(0), f32_arg(cpu, 1)); cpu.host.miles.set_effects_level(handle, level); 0 }
        "_AIL_set_3D_sample_obstruction@8" 2 |_cpu| { 0 }
        "_AIL_set_3D_sample_occlusion@8" 2 |_cpu| { 0 }
        "_AIL_set_3D_sample_preference@12" 3 |cpu| {
            let (handle, name, value) = (cpu.arg(0), cpu.string(cpu.arg(1)), cpu.arg(2));
            if value != 0 && name == "Effect volume" {
                let volume = f32::from_bits(cpu.r32(value));
                cpu.host.miles.set_effect_volume(handle, volume);
            }
            0
        }
        "_AIL_3D_sample_attribute@12" 3 |cpu| { let value = cpu.arg(2); if value != 0 { cpu.w32(value, 0); } 0 }
        "_AIL_set_3D_position@16" 4 |cpu| {
            let (object, place) = (cpu.arg(0), [f32_arg(cpu, 1), f32_arg(cpu, 2), f32_arg(cpu, 3)]);
            if object == LISTENER {
                cpu.host.miles.listener = place;
            } else {
                sample(cpu, object).place = place;
            }
            0
        }
        "_AIL_3D_position@16" 4 |cpu| {
            let object = cpu.arg(0);
            let place = if object == LISTENER { cpu.host.miles.listener } else { sample(cpu, object).place };
            for (index, value) in place.iter().enumerate() {
                let at = cpu.arg(1 + index as u32);
                if at != 0 { cpu.w32(at, value.to_bits()); }
            }
            0
        }
        "_AIL_set_3D_velocity_vector@16" 4 |_cpu| { 0 }
        "_AIL_set_3D_orientation@28" 7 |cpu| {
            if cpu.arg(0) == LISTENER {
                cpu.host.miles.forward = [f32_arg(cpu, 1), f32_arg(cpu, 2), f32_arg(cpu, 3)];
                cpu.host.miles.up = [f32_arg(cpu, 4), f32_arg(cpu, 5), f32_arg(cpu, 6)];
            }
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(channels: u16, bits: u16, body: &[u8]) -> Vec<u8> {
        let mut data = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        data.extend(16u32.to_le_bytes());
        data.extend(1u16.to_le_bytes());
        data.extend(channels.to_le_bytes());
        data.extend(22_050u32.to_le_bytes());
        data.extend((22_050 * channels as u32 * bits as u32 / 8).to_le_bytes());
        data.extend((channels * bits / 8).to_le_bytes());
        data.extend(bits.to_le_bytes());
        data.extend(b"data");
        data.extend((body.len() as u32).to_le_bytes());
        data.extend(body);
        let size = (data.len() - 8) as u32;
        data[4..8].copy_from_slice(&size.to_le_bytes());
        data
    }

    #[test]
    fn eight_bit_wav_is_centred_on_128() {
        let sound = decode_wav(&wav(1, 8, &[128, 255, 0])).unwrap();
        assert_eq!(sound.channels, 1);
        assert_eq!(sound.rate, 22_050.0);
        assert_eq!(*sound.samples, vec![0.0, 127.0 / 128.0, -1.0]);
    }

    #[test]
    fn sixteen_bit_stereo_wav_keeps_both_channels() {
        let sound = decode_wav(&wav(2, 16, &[0, 0x40, 0, 0xc0])).unwrap();
        assert_eq!(sound.channels, 2);
        assert_eq!(*sound.samples, vec![0.5, -0.5]);
    }

    #[test]
    fn truncated_and_foreign_files_are_refused() {
        let whole = wav(1, 16, &[1, 2, 3, 4]);
        for length in 0..20 {
            assert!(decode_wav(&whole[..length]).is_none(), "{length} bytes");
        }
        let mut compressed = whole.clone();
        compressed[20] = 2; // ADPCM
        assert!(decode_wav(&compressed).is_none());
    }

    #[test]
    fn a_sample_to_the_right_is_louder_on_the_right() {
        let miles = Miles { listener: [0.0; 3], forward: [0.0, 0.0, 1.0], up: [0.0, 1.0, 0.0], ..Miles::default() };
        let sample = Sample { three_d: true, place: [5.0, 0.0, 0.0], near: 1.0, far: 100.0, ..Sample::default() };
        let (left, right) = gains(&miles, &sample);
        assert!(right > left && left > 0.0, "{left} {right}");
        let beyond = Sample { place: [200.0, 0.0, 0.0], ..sample };
        assert_eq!(gains(&miles, &beyond), (0.0, 0.0));
    }

    /// Needs OpenAL Soft, which the build image of a port with 3D sound has.
    /// The runtime's only test that opens a renderer, since OpenAL's current
    /// context belongs to the whole process.
    #[test]
    fn openal_soft_plays_3d_samples_as_the_plain_mix_does() {
        // At the mix rate, so that nothing is resampled.
        let tone: Vec<f32> = (0..400).map(|at| ((at % 40) as f32 - 20.0) / 40.0).collect();
        let sound = Sound { samples: Arc::new(tone), channels: 1, rate: MIX_RATE };
        // To the right, looping its second half twice more.
        let sample = Sample { sound: Some(sound), status: SMP_PLAYING, loops: 3, loop_start: 200.0, three_d: true, place: [5.0, 0.0, 3.0], near: 2.0, far: 100.0, ..Sample::default() };
        let play = |spatial: Spatial| {
            let mut miles = Miles { spatial, ..Miles::default() };
            miles.samples.insert(FIRST_SAMPLE, sample.clone());
            let mut out = Vec::new();
            let mut peak = 0.0;
            // Uneven blocks, as the pump's are; stopped for one in between.
            for (block, frames) in [100, 333, 7, 50, 260, 200, 100].into_iter().enumerate() {
                let status = &mut miles.samples.get_mut(&FIRST_SAMPLE).unwrap().status;
                if block == 3 {
                    *status = SMP_STOPPED;
                } else if *status == SMP_STOPPED {
                    *status = SMP_PLAYING;
                }
                let mut part = vec![0.0; frames * 2];
                mix(&mut miles, &mut part, &mut vec![0.0; frames * 2], &mut peak);
                out.extend(part);
            }
            (out, peak, miles)
        };
        let (plain, plain_peak, _) = play(Spatial::Plain);
        let (openal, openal_peak, mut miles) = play(open_renderer(Layout::Stereo));
        assert!(matches!(miles.spatial, Spatial::OpenAl(_)), "OpenAL Soft opens");
        // The stopped block, from frame 440, may hold the end of the closed
        // stream: the few frames it had taken, fading.
        let stopped = 440..490;
        for (at, (want, got)) in plain.iter().zip(&openal).enumerate() {
            assert!(stopped.contains(&(at / 2)) || (want - got).abs() < 1e-3, "frame {} side {}: {got} for {want}", at / 2, at % 2);
        }
        assert_eq!(openal_peak, plain_peak);
        let [left, right, ..] = miles.peaks_3d;
        assert!(right > left && left > 0.0, "{left} {right}");
        assert_eq!(miles.samples[&FIRST_SAMPLE].status, SMP_DONE, "400 frames and twice 200 more");
        let step = |miles: &mut Miles, part: &mut [f32]| mix(miles, part, &mut vec![0.0; part.len()], &mut 0.0);
        step(&mut miles, &mut [0.0; 400]);
        assert!(miles.voices.is_empty());
        // Started again, it gets a new stream from the beginning.
        let again = miles.samples.get_mut(&FIRST_SAMPLE).unwrap();
        (again.status, again.position, again.loops) = (SMP_PLAYING, 0.0, 1);
        let mut part = vec![0.0; 200];
        step(&mut miles, &mut part);
        assert!(part.iter().any(|&s| s != 0.0) && miles.voices.len() == 1);
        // Set elsewhere while playing, the stream starts over from there.
        miles.samples.get_mut(&FIRST_SAMPLE).unwrap().position = 390.0;
        let mut rest = vec![0.0; 400];
        step(&mut miles, &mut rest);
        assert!(rest[64 * 2..].iter().all(|&s| s == 0.0), "ten frames were left");
        // A released sample's stream is closed.
        miles.samples.insert(FIRST_SAMPLE + 1, sample.clone());
        step(&mut miles, &mut [0.0; 20]);
        assert_eq!(miles.voices.len(), 1);
        miles.samples.remove(&(FIRST_SAMPLE + 1));
        step(&mut miles, &mut [0.0; 20]);
        assert!(miles.voices.is_empty());
        drop(miles);
        a_room_rings_after_its_sound();
        speaker_modes_place_sounds();
    }

    /// A fifth of a second of noise from `place`, as the four channels of the
    /// mix; the listener looks along +z with +x to the right. The noise is
    /// white, or with each sample the mean of `smooth` of them, which takes the
    /// high frequencies out.
    fn placed(driver: Driver, speakers: u32, place: [f32; 3], smooth: usize) -> [Vec<f32>; 4] {
        let mut seed = 7u32;
        let white: Vec<f32> = (0..8_820 + smooth)
            .map(|_| {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                (seed >> 16) as f32 / 65_536.0 - 0.5
            })
            .collect();
        let noise: Vec<f32> = white.windows(smooth).take(8_820).map(|part| part.iter().sum::<f32>() / smooth as f32).collect();
        let sound = Sound { samples: Arc::new(noise), channels: 1, rate: MIX_RATE };
        let mut miles = Miles::default();
        miles.set_provider(driver);
        miles.set_speakers(speakers);
        miles.samples.insert(FIRST_SAMPLE, Sample { sound: Some(sound), status: SMP_PLAYING, three_d: true, place, near: 100.0, far: 200.0, ..Sample::default() });
        let mut heard: [Vec<f32>; 4] = Default::default();
        for _ in 0..20 {
            let (mut front, mut rear) = (vec![0.0; 441 * 2], vec![0.0; 441 * 2]);
            mix(&mut miles, &mut front, &mut rear, &mut 0.0);
            for (channel, pair) in [(0, &front), (1, &front), (2, &rear), (3, &rear)] {
                heard[channel].extend(pair.iter().skip(channel % 2).step_by(2));
            }
        }
        assert!(matches!(&miles.spatial, Spatial::OpenAl(renderer) if renderer.layout() == layout_for(driver, speakers)), "{driver:?} {speakers}");
        heard
    }

    /// Part of the one test that opens renderers.
    fn speaker_modes_place_sounds() {
        const AHEAD: [f32; 3] = [0.0, 0.0, 5.0];
        const BEHIND: [f32; 3] = [0.0, 0.0, -5.0];
        const RIGHT: [f32; 3] = [5.0, 0.0, 0.0];
        let power = |channel: &[f32]| channel.iter().map(|value| value * value).sum::<f32>();
        let total = |heard: &[Vec<f32>; 4]| heard.iter().map(|channel| power(channel)).sum::<f32>();
        // How alike two channels are: 1 the same, -1 one the other upside down.
        let alike = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>() / (power(a) * power(b)).sqrt().max(1e-12);

        // No mode is much louder or quieter than plain stereo, with a sound
        // that is mostly below 3 kHz. (From behind, headphones take the high
        // frequencies down, as ears do.)
        const SMOOTH: usize = 8;
        let stereo = total(&placed(Driver::Software, 0, AHEAD, SMOOTH));
        let mut ratios = Vec::new();
        for speakers in [1, 2, 4] {
            for place in [AHEAD, RIGHT, BEHIND] {
                ratios.push((speakers, place, total(&placed(Driver::Software, speakers, place, SMOOTH)) / stereo));
            }
        }
        println!("of stereo's power ahead: {ratios:?}");
        assert!(ratios.iter().all(|&(_, _, ratio)| (0.6..2.2).contains(&ratio)), "{ratios:?}");
        let placed = |driver, speakers, place| placed(driver, speakers, place, 1);

        // Headphones: a sound on the right reaches the right ear louder and
        // earlier. So does A3D's *Normal*.
        for (driver, speakers) in [(Driver::Software, 1), (Driver::A3d, 0)] {
            let heard = placed(driver, speakers, RIGHT);
            let (left, right) = (power(&heard[0]), power(&heard[1]));
            assert!(right > 2.0 * left && left > 0.0, "{driver:?}: left {left}, right {right}");
            let lag = (-60i32..=60)
                .max_by(|&a, &b| {
                    let at = |lag: i32| (100..4_000).map(|n| heard[1][n] * heard[0][(n as i32 + lag) as usize]).sum::<f32>();
                    at(a).total_cmp(&at(b))
                })
                .unwrap();
            assert!(lag > 10, "{driver:?}: the left ear is {lag} frames after the right");
        }

        // Four speakers, with both of the menu's entries.
        for speakers in [3, 4] {
            let ahead = placed(Driver::Software, speakers, AHEAD);
            assert!(power(&ahead[0]) + power(&ahead[1]) > 4.0 * (power(&ahead[2]) + power(&ahead[3])));
            let behind = placed(Driver::Eax2, speakers, BEHIND);
            assert!(power(&behind[2]) + power(&behind[3]) > 4.0 * (power(&behind[0]) + power(&behind[1])));
            let right = placed(Driver::A3d, speakers, RIGHT);
            assert!(power(&right[1]) + power(&right[3]) > 4.0 * (power(&right[0]) + power(&right[2])));
        }

        // Matrix: in front both channels move together, behind against each
        // other; nothing in the rear pair. `dolby` always plays it.
        for (driver, speakers) in [(Driver::Software, 2), (Driver::Dolby, 0)] {
            let ahead = placed(driver, speakers, AHEAD);
            assert!(alike(&ahead[0], &ahead[1]) > 0.5, "{}", alike(&ahead[0], &ahead[1]));
            let behind = placed(driver, speakers, BEHIND);
            assert!(alike(&behind[0], &behind[1]) < -0.5, "{}", alike(&behind[0], &behind[1]));
            assert_eq!(total(&behind), power(&behind[0]) + power(&behind[1]));
        }

        // Another setting while a sound plays: another renderer, and new streams.
        let mut miles = Miles::default();
        let sound = Sound { samples: Arc::new(vec![0.25; 44_100]), channels: 1, rate: MIX_RATE };
        miles.samples.insert(FIRST_SAMPLE, Sample { sound: Some(sound), status: SMP_PLAYING, three_d: true, place: BEHIND, near: 100.0, far: 200.0, ..Sample::default() });
        for (speakers, has_rear) in [(0, false), (4, true), (0, false)] {
            miles.set_speakers(speakers);
            assert_eq!(miles.channels(), if has_rear { 4 } else { 2 });
            let (mut front, mut rear) = (vec![0.0; 2_000], vec![0.0; 2_000]);
            mix(&mut miles, &mut front, &mut rear, &mut 0.0);
            assert!(front.iter().chain(&rear).any(|&value| value != 0.0));
            assert_eq!(rear.iter().any(|&value| value != 0.0), has_rear, "speaker type {speakers}");
            assert_eq!(miles.voices.len(), 1);
        }
    }

    #[test]
    fn the_driver_and_the_speaker_setting_choose_the_layout() {
        use Layout::{Headphones, Matrix, Quad, Stereo};
        // Speaker types 0 to 4.
        for (driver, wanted) in [
            (Driver::Software, [Stereo, Headphones, Matrix, Quad, Quad]),
            (Driver::Eax, [Stereo, Headphones, Matrix, Quad, Quad]),
            (Driver::Eax2, [Stereo, Headphones, Matrix, Quad, Quad]),
            (Driver::A3d, [Headphones, Headphones, Matrix, Quad, Quad]),
            (Driver::Dolby, [Matrix; 5]),
        ] {
            assert_eq!([0, 1, 2, 3, 4].map(|speakers| layout_for(driver, speakers)), wanted, "{driver:?}");
        }
    }

    /// What's heard of a tenth of a second of noise at the listener, one second
    /// and more after it started: the loudest from there to a second and a half.
    fn tail(driver: Driver, room: Option<u32>, level: Option<f32>) -> f32 {
        let mut seed = 1u32;
        let noise: Vec<f32> = (0..4_410)
            .map(|_| {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                (seed >> 16) as f32 / 65_536.0 - 0.5
            })
            .collect();
        let sound = Sound { samples: Arc::new(noise), channels: 1, rate: MIX_RATE };
        // A3D without a speaker setting renders for headphones.
        let mut miles = Miles { spatial: open_renderer(layout_for(driver, 0)), rendered_for: layout_for(driver, 0), ..Miles::default() };
        miles.set_provider(driver);
        if let Some(room) = room {
            miles.set_room(room);
        }
        miles.samples.insert(FIRST_SAMPLE, Sample { sound: Some(sound), status: SMP_PLAYING, three_d: true, reverb: level, ..Sample::default() });
        let mut out = vec![0.0; 66_150 * 2];
        for block in out.chunks_mut(441 * 2) {
            mix(&mut miles, block, &mut [0.0; 441 * 2], &mut 0.0);
        }
        assert_eq!(miles.samples[&FIRST_SAMPLE].status, SMP_DONE);
        out[44_100 * 2..].iter().fold(0.0, |peak, s| s.abs().max(peak))
    }

    /// Part of the one test that opens renderers.
    fn a_room_rings_after_its_sound() {
        const ROOM: u32 = 2;
        const CAVE: u32 = 8;
        let cave = tail(Driver::Software, Some(CAVE), Some(0.5));
        assert!(cave > 1e-3, "{cave}");
        let room = tail(Driver::Software, Some(ROOM), Some(0.5));
        assert!(room < cave / 4.0, "a room's reverb {room} dies sooner than a cave's {cave}");
        for (driver, level) in [(Driver::Eax, None), (Driver::Eax2, Some(0.5))] {
            let heard = tail(driver, Some(CAVE), level);
            assert!(heard > 1e-3, "{driver:?}: {heard}");
        }
        // The reverb off (no room is set), a level of 0, and A3D, which has none.
        for (driver, room, level) in [(Driver::Software, None, Some(0.5)), (Driver::Eax2, Some(CAVE), Some(0.0)), (Driver::A3d, Some(CAVE), None)] {
            let heard = tail(driver, room, level);
            assert!(heard < 1e-5, "{driver:?}, room {room:?}: {heard}");
        }
    }

    #[test]
    fn each_driver_takes_its_own_level_into_the_room() {
        let sound = Sound { samples: Arc::new(vec![0.0; 4]), channels: 1, rate: MIX_RATE };
        // Four times the full-volume distance away.
        let sample = Sample { sound: Some(sound), three_d: true, place: [0.0, 0.0, 8.0], near: 2.0, far: 100.0, ..Sample::default() };
        let send = |driver: Driver, level: Option<f32>, effect: Option<f32>| {
            let mut miles = Miles::default();
            miles.set_provider(driver);
            miles.set_room(5);
            miles.samples.insert(FIRST_SAMPLE, sample.clone());
            if let Some(level) = level {
                miles.set_effects_level(FIRST_SAMPLE, level);
            }
            if let Some(effect) = effect {
                miles.set_effect_volume(FIRST_SAMPLE, effect);
            }
            let (send, hf) = room_send(&miles, &miles.samples[&FIRST_SAMPLE]);
            (send / MASTER_LEVEL, hf)
        };
        let near = |(send, hf): (f32, f32), want: (f32, f32)| assert!((send - want.0).abs() < 1e-5 && (hf - want.1).abs() < 1e-5, "{send} {hf} for {want:?}");
        // Software: the engine's number, falling off as the direct sound does.
        near(send(Driver::Software, None, Some(0.4)), (0.4 * 0.25, 1.0));
        near(send(Driver::Software, Some(0.9), None), (0.0, 1.0));
        // EAX: OpenAL Soft's send by distance (the direct sound at a quarter,
        // 6 m beyond the minimum distance, the preset's decay time), whatever a
        // sample is told; the volume is the room's late reverb, not the send.
        let by_card = |decay_time| recomp_audio3d::eax::room_send(0.25, 6.0, decay_time);
        let eax = by_card(Eax1::preset(5).unwrap().decay_time);
        assert!(eax > 0.9, "near full, far above the direct sound: {eax}");
        near(send(Driver::Eax, Some(-1.0), Some(0.9)), (eax, 1.0));
        // EAX 2: the sample's level, also for the high frequencies on top. The
        // environment's own level is the room's, not counted here again.
        near(send(Driver::Eax2, Some(0.5), None), (0.5 * by_card(ROOMS[5].decay_time), 0.5));
        near(send(Driver::Eax2, Some(-1.0), None), (by_card(ROOMS[5].decay_time), 1.0));
        near(send(Driver::Eax2, Some(0.000_05), None), (0.0, 0.0));
        near(send(Driver::A3d, Some(0.5), Some(0.5)), (0.0, 1.0));
        // Beyond the maximum distance nothing is heard, nor sent.
        let mut miles = Miles::default();
        miles.set_provider(Driver::Eax);
        miles.set_room(5);
        miles.samples.insert(FIRST_SAMPLE, Sample { place: [0.0, 0.0, 200.0], ..sample.clone() });
        assert_eq!(room_send(&miles, &miles.samples[&FIRST_SAMPLE]).0, 0.0);
    }

    #[test]
    fn each_driver_plays_the_room_as_its_reference_does() {
        const CAVE: u32 = 8;
        let room = |driver: Driver, volume: Option<f32>| {
            let mut miles = Miles::default();
            miles.set_provider(driver);
            assert_eq!(miles.room_for(), None, "no room until the game sets one");
            miles.set_room(CAVE);
            if let Some(volume) = volume {
                miles.eax_volume = volume;
            }
            miles.room_for().unwrap()
        };
        // EAX: OpenAL Soft's EAX 1.0 room, the preset with the engine's volume
        // as the late reverb's level; reflections and the room's level stay.
        let eax = room(Driver::Eax, Some(0.2));
        assert_eq!((eax.decay_time, eax.decay_hf_ratio, eax.late_gain), (2.886, 1.304, 0.2));
        assert_eq!((eax.gain, eax.reflections_gain), (ROOMS[8].gain, ROOMS[8].reflections_gain));
        // EAX 2: the environment as it is, its own level included.
        assert_eq!(room(Driver::Eax2, None), ROOMS[8]);
        // The software providers: the environment at full level.
        assert_eq!(room(Driver::Software, None), Room { gain: 1.0, ..ROOMS[8] });
    }

    #[test]
    fn a_low_rate_sample_has_no_mirror_tone_near_its_rate() {
        // A 200 Hz hum made for 11025 Hz, played as a looping 2D sample: held
        // samples put a copy at 10825 Hz only 35 dB down (Drakan's cave whine).
        use recomp_host::sound::measure;
        let tone: Vec<f32> = measure::tone(200.0, 11_025.0).iter().map(|&s| s as f32 / 32768.0).collect();
        let sound = Sound { samples: Arc::new(tone), channels: 1, rate: 11_025.0 };
        let mut miles = Miles::default();
        miles.samples.insert(FIRST_SAMPLE, Sample { sound: Some(sound), status: SMP_PLAYING, loops: 0, ..Sample::default() });
        let mut out = vec![0.0; 44_100 * 2];
        mix(&mut miles, &mut out, &mut [0.0; 44_100 * 2], &mut 0.0);
        let left: Vec<f32> = out.iter().step_by(2).copied().collect();
        let below = measure::mirror_below(&left, 200.0, 11_025.0, MIX_RATE);
        assert!(below < -55.0, "the mirror tone is only {below:.1} dB below the hum");
    }

    #[test]
    fn between_the_last_frame_of_a_loop_and_its_start() {
        // Frames 0.1, 0.2, 0.3, 0.4 looping from frame 2, read at half steps.
        let sound = Sound { samples: Arc::new(vec![0.1, 0.2, 0.3, 0.4]), channels: 1, rate: MIX_RATE };
        let at = |position: f64, loops: u32| {
            let sample = Sample { sound: Some(sound.clone()), position, loops, loop_start: 2.0, ..Sample::default() };
            sound_between(&sound, &sample, 0, loop_span(&sample, 4.0))
        };
        assert!((at(0.5, 0) - 0.15).abs() < 1e-6);
        // After the last frame comes the loop's start, 0.3, again.
        assert!((at(3.5, 0) - 0.35).abs() < 1e-6);
        // Played once, silence follows the end.
        assert!((at(3.5, 1) - 0.2).abs() < 1e-6);
    }

    #[test]
    fn the_engine_finds_each_provider_by_the_start_of_its_name() {
        // What it looks for, for `s_milesdriver` software, dolby, eax, eax2 and
        // a3d, comparing that many letters whatever their case.
        let wanted = ["miles", "dolby", "Creative Labs EAX (TM)", "Creative Labs EAX 2", "Aureal A3D Interactive"];
        for (index, want) in wanted.iter().enumerate() {
            let found: Vec<Driver> = DRIVERS.iter().filter(|(_, name)| name.get(..want.len()).is_some_and(|start| start.eq_ignore_ascii_case(want))).map(|&(driver, _)| driver).collect();
            assert_eq!(found, [DRIVERS[index].0], "{want}");
        }
        assert_eq!(driver_of(FIRST_PROVIDER + 3), Some(DRIVERS[3]));
        assert_eq!(driver_of(LISTENER), None);
    }

    #[test]
    fn a_new_provider_has_no_room_and_a_room_starts_at_its_level() {
        let mut miles = Miles::default();
        miles.set_provider(Driver::Eax);
        miles.set_room(8);
        assert_eq!((miles.room, miles.eax_volume), (Some(8), 0.5));
        miles.set_room(26);
        assert_eq!(miles.room, Some(8), "there are 26 environments");
        miles.set_provider(Driver::Eax2);
        assert_eq!((miles.room, miles.eax_volume), (None, 0.0));
    }

    #[test]
    fn a_loop_starts_again_at_its_block_start() {
        // Four frames at the mix rate, looping from frame 2 to the end, for ever.
        let sound = Sound { samples: Arc::new(vec![0.1, 0.2, 0.3, 0.4]), channels: 1, rate: MIX_RATE };
        let sample = Sample { sound: Some(sound), status: SMP_PLAYING, loops: 0, loop_start: 2.0, volume: 1.0, ..Sample::default() };
        let mut miles = Miles::default();
        miles.samples.insert(FIRST_SAMPLE, sample.clone());
        let mut out = vec![0.0; 16];
        let mut peak = 0.0;
        mix(&mut miles, &mut out, &mut [0.0; 16], &mut peak);
        let played: Vec<f32> = out.chunks(2).map(|frame| frame[0] / (MASTER_LEVEL * 0.5 * 2.0)).collect();
        let expected = [0.1, 0.2, 0.3, 0.4, 0.3, 0.4, 0.3, 0.4];
        for (got, want) in played.iter().zip(expected) {
            assert!((got - want).abs() < 1e-5, "{played:?}");
        }
        // Played once, it ends at the sound's end, not at the block.
        let mut once = Miles::default();
        once.samples.insert(FIRST_SAMPLE, Sample { loops: 1, ..sample });
        mix(&mut once, &mut [0.0; 16], &mut [0.0; 16], &mut peak);
        assert_eq!(once.samples[&FIRST_SAMPLE].status, SMP_DONE);
    }
}
