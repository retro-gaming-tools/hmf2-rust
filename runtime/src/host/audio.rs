//! Sound: DirectSound buffers and CD music, mixed in software and sent to SDL3.
//! Time decides how much to mix, so buffers finish with or without a device.

use crate::cpu::{Cpu, GuestFn};
use crate::host::{ddraw, table};
use crate::sys;
use lewton::inside_ogg::OggStreamReader;
use std::collections::{HashMap, VecDeque};
use std::ffi::{c_char, c_int, c_void, CStr};
use std::time::{Duration, Instant};

const DS_OK: u32 = 0;
const MIX_RATE: f64 = 44_100.0;
const MAX_MIX_SECONDS: f64 = 0.25;
/// Frames of silence put ahead of the sound when the device has run dry (46 ms),
/// so that late and uneven rounds don't leave it waiting.
const CUSHION: usize = 2048;
/// With this many frames waiting at the device, new sound is dropped.
const MOST_QUEUED: usize = 4 * CUSHION;
const FORMAT_F32: u32 = 0x8120;
const PLAYBACK_DEVICE: u32 = 0xffff_ffff;
const INIT_AUDIO: u32 = 0x10;
const MUSIC_LEVEL: f32 = 0.7;
const STATUS_PLAYING: u32 = 1;
const STATUS_LOOPING: u32 = 4;
const PLAY_LOOPING: u32 = 1;
const BUFFER_PRIMARY: u32 = 1;
const MCI_OPEN: u32 = 0x803;
const MCI_PLAY: u32 = 0x806;
const MCI_STOP: u32 = 0x808;
const MCI_STATUS: u32 = 0x814;
const MCI_DEVICE: u32 = 1;
const MM_MCINOTIFY: u32 = 0x3b9;
const MCI_NOTIFY_SUCCESSFUL: u32 = 1;

type Pointer = *mut c_void;

#[derive(Clone, Copy, Default)]
struct Buffer {
    data: u32,
    size: u32,
    channels: u32,
    bits: u32,
    frequency: f64,
    /// The rate the buffer was made for, which `SetFrequency(0)`
    /// (`DSBFREQUENCY_ORIGINAL`) goes back to.
    native_rate: f64,
    volume: f64,
    pan: f64,
    playing: bool,
    looping: bool,
    position: f64,
    /// COM references: 1 when made, and the buffer and its samples are freed at 0.
    references: u32,
}

struct Music {
    reader: OggStreamReader<std::fs::File>,
    samples: VecDeque<f32>,
    channels: usize,
    rate: f64,
    fraction: f64,
    track: u32,
    last_track: u32,
}

pub struct Audio {
    buffers: HashMap<u32, Buffer>,
    /// Buffers freed since the start, for the heap log line.
    freed: u64,
    device_vtable: u32,
    buffer_vtable: u32,
    output: Option<Output>,
    last_mix: Instant,
    music: Option<Music>,
    /// The loudest sample since the last `audio` script step, for headless checks.
    pub peak: f32,
    pub peak_music: f32,
    /// The finished mix since the `record` script step, for the `wav` step.
    pub record: Option<Recording>,
    /// The CD line's volume in the mixer, from 0 to `MIXER_MAXIMUM`, which
    /// scales the music as it did the CD's output.
    music_volume: u32,
}

impl Audio {
    /// For the heap log line: the sound buffers and the guest memory of their samples.
    /// (Miles' samples live in the runtime's own memory, not on the game's heap.)
    pub fn held(&self) -> String {
        let bytes: u64 = self.buffers.values().filter(|b| b.data != 0).map(|b| b.size as u64).sum();
        format!("{} sound buffers ({} MiB; {} freed so far)", self.buffers.len(), bytes >> 20, self.freed)
    }
}

/// One reference more to a buffer; 1 for one not known (made by nobody here).
fn add_ref_buffer(cpu: &mut Cpu, this: u32) -> u32 {
    match cpu.host.audio.buffers.get_mut(&this) {
        Some(buffer) => {
            buffer.references += 1;
            buffer.references
        }
        None => 1,
    }
}

/// One reference fewer; at none the buffer stops and its samples and object are
/// freed, as DirectSound frees them. Until 2026-12-11 Release did nothing and
/// every buffer's samples stayed on the game's heap (Drakan's copy: 241 buffers,
/// 13 MiB, after some level loads).
fn release_buffer(cpu: &mut Cpu, this: u32) -> u32 {
    let audio = &mut cpu.host.audio;
    let Some(buffer) = audio.buffers.get_mut(&this) else { return 0 };
    buffer.references = buffer.references.saturating_sub(1);
    let left = buffer.references;
    if left == 0 {
        let removed = audio.buffers.remove(&this).unwrap();
        audio.freed += 1;
        if removed.data != 0 {
            cpu.release(removed.data);
        }
        cpu.release(this);
    }
    left
}

impl Default for Audio {
    fn default() -> Audio {
        Audio {
            buffers: HashMap::new(),
            freed: 0,
            device_vtable: 0,
            buffer_vtable: 0,
            output: None,
            last_mix: Instant::now(),
            music: None,
            peak: 0.0,
            peak_music: 0.0,
            record: None,
            // A game that never sets it plays its music as loud as the CD was.
            music_volume: MIXER_MAXIMUM,
        }
    }
}

/// The finished mix, as it goes to the sound device.
#[derive(Default)]
pub struct Recording {
    pub channels: u32,
    pub samples: Vec<f32>,
}

impl Recording {
    /// Adds a block. One with another number of channels starts it again.
    fn add(&mut self, channels: u32, block: &[f32]) {
        if self.channels != channels {
            (self.channels, self.samples) = (channels, Vec::new());
        }
        self.samples.extend_from_slice(block);
    }

    pub fn seconds(&self) -> f64 {
        self.samples.len() as f64 / self.channels.max(1) as f64 / MIX_RATE
    }

    /// As a 16-bit WAV file, where 8-bit levels stay exact: each is a
    /// multiple of 256.
    pub fn wav(&self) -> Vec<u8> {
        let (rate, channels) = (MIX_RATE as u32, self.channels.max(1));
        let bytes = self.samples.len() as u32 * 2;
        let mut file = Vec::with_capacity(44 + bytes as usize);
        file.extend_from_slice(b"RIFF");
        file.extend_from_slice(&(36 + bytes).to_le_bytes());
        file.extend_from_slice(b"WAVEfmt ");
        file.extend_from_slice(&16u32.to_le_bytes());
        // PCM.
        file.extend_from_slice(&1u16.to_le_bytes());
        file.extend_from_slice(&(channels as u16).to_le_bytes());
        file.extend_from_slice(&rate.to_le_bytes());
        file.extend_from_slice(&(rate * 2 * channels).to_le_bytes());
        file.extend_from_slice(&(2 * channels as u16).to_le_bytes());
        file.extend_from_slice(&16u16.to_le_bytes());
        file.extend_from_slice(b"data");
        file.extend_from_slice(&bytes.to_le_bytes());
        for value in &self.samples {
            file.extend_from_slice(&((value * 32768.0).round().clamp(-32768.0, 32767.0) as i16).to_le_bytes());
        }
        file
    }
}

/// Two stereo pairs as four channels: front left and right, rear left and right.
fn four(front: &[f32], rear: &[f32]) -> Vec<f32> {
    front.chunks_exact(2).zip(rear.chunks_exact(2)).flat_map(|(front, rear)| [front[0], front[1], rear[0], rear[1]]).collect()
}

macro_rules! method {
    ($offset:expr, $arguments:expr, |$cpu:ident| $body:block) => {
        ($offset, $arguments, (|$cpu: &mut Cpu| { let result: u32 = $body; $cpu.finish(result, $arguments); }) as GuestFn)
    };
}

fn buffer_mut<'a>(cpu: &'a mut Cpu, at: u32) -> &'a mut Buffer {
    cpu.host.audio.buffers.entry(at).or_default()
}

/// A stream of float samples to the system's default sound device, and what
/// SDL says of that device.
pub struct Output {
    stream: Pointer,
    put: unsafe extern "C" fn(Pointer, *const c_void, c_int) -> bool,
    queued: unsafe extern "C" fn(Pointer) -> c_int,
    destroy: unsafe extern "C" fn(Pointer),
    /// The stream's channels.
    pub channels: u32,
    /// SDL's audio driver, such as `pipewire`, and the device's name.
    pub driver: String,
    pub device: String,
    /// The channels and rate the system offered, before this stream asked for
    /// its own.
    pub offered: Option<(i32, i32)>,
}

impl Output {
    /// Opens a stream of `channels` (2, or 4 for front and rear pairs); the
    /// system fits it to the device's own speakers.
    pub fn open(channels: u32) -> Result<Output, String> {
        // SAFETY: each type is the one SDL3's headers give the name.
        unsafe {
            let library = sys::open_sdl();
            if library.is_null() {
                return Err("SDL3 couldn't be loaded".to_string());
            }
            let find = |name: &str| sys::symbol(library, name);
            let error: unsafe extern "C" fn() -> *const c_char = std::mem::transmute(find("SDL_GetError"));
            let problem = |what: &str| format!("{what}: {}", text(error()));
            let init: unsafe extern "C" fn(u32) -> bool = std::mem::transmute(find("SDL_InitSubSystem"));
            if !init(INIT_AUDIO) {
                return Err(problem("SDL's sound didn't start"));
            }
            let format: unsafe extern "C" fn(u32, *mut [c_int; 3], *mut c_int) -> bool = std::mem::transmute(find("SDL_GetAudioDeviceFormat"));
            let (mut spec, mut frames) = ([0; 3], 0);
            let offered = format(PLAYBACK_DEVICE, &mut spec, &mut frames).then_some((spec[1], spec[2]));
            let open: unsafe extern "C" fn(u32, *const [c_int; 3], Pointer, Pointer) -> Pointer = std::mem::transmute(find("SDL_OpenAudioDeviceStream"));
            let resume: unsafe extern "C" fn(Pointer) -> bool = std::mem::transmute(find("SDL_ResumeAudioStreamDevice"));
            let spec = [FORMAT_F32 as c_int, channels as c_int, MIX_RATE as c_int];
            let stream = open(PLAYBACK_DEVICE, &spec, std::ptr::null_mut(), std::ptr::null_mut());
            if stream.is_null() {
                return Err(problem("no sound device opened"));
            }
            resume(stream);
            let driver: unsafe extern "C" fn() -> *const c_char = std::mem::transmute(find("SDL_GetCurrentAudioDriver"));
            let device_of: unsafe extern "C" fn(Pointer) -> u32 = std::mem::transmute(find("SDL_GetAudioStreamDevice"));
            let name: unsafe extern "C" fn(u32) -> *const c_char = std::mem::transmute(find("SDL_GetAudioDeviceName"));
            Ok(Output {
                stream,
                put: std::mem::transmute(find("SDL_PutAudioStreamData")),
                queued: std::mem::transmute(find("SDL_GetAudioStreamQueued")),
                destroy: std::mem::transmute(find("SDL_DestroyAudioStream")),
                channels,
                driver: text(driver()),
                device: text(name(device_of(stream))),
                offered,
            })
        }
    }

    pub fn put(&self, samples: &[f32]) {
        unsafe { (self.put)(self.stream, samples.as_ptr() as *const c_void, std::mem::size_of_val(samples) as c_int) };
    }

    /// Bytes put and not yet taken by the device.
    pub fn queued_bytes(&self) -> usize {
        unsafe { (self.queued)(self.stream) }.max(0) as usize
    }

    /// One line for the log.
    pub fn describe(&self) -> String {
        let offered = match self.offered {
            Some((channels, rate)) => format!("{channels} channels at {rate} Hz"),
            None => "unknown".to_string(),
        };
        format!("SDL audio driver {}, device {:?}, the system offers {offered}", self.driver, self.device)
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        unsafe { (self.destroy)(self.stream) };
    }
}

/// A C string from SDL, or nothing.
unsafe fn text(at: *const c_char) -> String {
    if at.is_null() {
        return String::new();
    }
    CStr::from_ptr(at).to_string_lossy().into_owned()
}

fn open_stream(audio: &mut Audio, channels: u32) {
    if std::env::var_os("RECOMP_HEADLESS").is_some() {
        return;
    }
    match Output::open(channels) {
        Ok(output) => {
            let mixing = if channels == 4 { "four speakers" } else { "stereo" };
            crate::runlog::line(&format!("sound: {}; mixing {mixing}", output.describe()));
            audio.output = Some(output);
        }
        Err(problem) => crate::runlog::line(&format!("sound: {problem}")),
    }
}

/// Opens the sound device for a sound library the runtime plays itself (Miles).
pub fn open_device(cpu: &mut Cpu) {
    if cpu.host.audio.output.is_none() {
        let channels = cpu.host.miles.channels();
        open_stream(&mut cpu.host.audio, channels);
    }
}

fn create_buffer(cpu: &mut Cpu) -> u32 {
    let (description, out) = (cpu.arg(1), cpu.arg(2));
    let flags = cpu.r32(description + 4);
    let size = cpu.r32(description + 8);
    let format = cpu.r32(description + 16);
    let vtable = cpu.host.audio.buffer_vtable;
    let at = ddraw::object(cpu, vtable);
    let (channels, rate, bits) = if format != 0 {
        (cpu.r16(format + 2) as u32, cpu.r32(format + 4), cpu.r16(format + 14) as u32)
    } else {
        (2, 22_050, 16)
    };
    let data = if flags & BUFFER_PRIMARY != 0 { 0 } else { cpu.allocate(size.max(1)) };
    if data != 0 {
        cpu.fill(data, size, 0);
    }
    *buffer_mut(cpu, at) = Buffer { data, size, channels, bits, frequency: rate as f64, native_rate: rate as f64, references: 1, ..Buffer::default() };
    cpu.w32(out, at);
    DS_OK
}

fn lock(cpu: &mut Cpu) -> u32 {
    let (this, offset, wanted, first, first_size, second, second_size) =
        (cpu.arg(0), cpu.arg(1), cpu.arg(2), cpu.arg(3), cpu.arg(4), cpu.arg(5), cpu.arg(6));
    let buffer = *buffer_mut(cpu, this);
    let wanted = wanted.min(buffer.size);
    let offset = offset % buffer.size.max(1);
    let run = wanted.min(buffer.size - offset);
    cpu.w32(first, buffer.data + offset);
    cpu.w32(first_size, run);
    if second != 0 {
        cpu.w32(second, if wanted > run { buffer.data } else { 0 });
    }
    if second_size != 0 {
        cpu.w32(second_size, wanted - run);
    }
    DS_OK
}

fn build_tables(cpu: &mut Cpu) {
    if cpu.host.audio.device_vtable != 0 {
        return;
    }
    let common: [ddraw::Method; 2] = [method!(0x04, 1, |_cpu| { 1 }), method!(0x08, 1, |_cpu| { 0 })];
    let mut device = common.to_vec();
    device.extend([
        method!(0x0c, 4, |cpu| { create_buffer(cpu) }),
        method!(0x18, 3, |_cpu| { DS_OK }),
    ]);
    // A buffer counts its references, and its last Release frees it.
    let mut buffer = vec![
        method!(0x04, 1, |cpu| { let this = cpu.arg(0); add_ref_buffer(cpu, this) }),
        method!(0x08, 1, |cpu| { let this = cpu.arg(0); release_buffer(cpu, this) }),
    ];
    buffer.extend([
        method!(0x10, 3, |cpu| {
            let (this, play, write) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
            let at = buffer_mut(cpu, this).position as u32;
            if play != 0 { cpu.w32(play, at); }
            if write != 0 { cpu.w32(write, at); }
            DS_OK
        }),
        method!(0x18, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = buffer_mut(cpu, this).volume as i32 as u32; cpu.w32(at, value); DS_OK }),
        method!(0x1c, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = buffer_mut(cpu, this).pan as i32 as u32; cpu.w32(at, value); DS_OK }),
        method!(0x20, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = buffer_mut(cpu, this).frequency as u32; cpu.w32(at, value); DS_OK }),
        method!(0x24, 2, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            let buffer = *buffer_mut(cpu, this);
            let status = if buffer.playing { STATUS_PLAYING | if buffer.looping { STATUS_LOOPING } else { 0 } } else { 0 };
            cpu.w32(at, status);
            DS_OK
        }),
        method!(0x2c, 8, |cpu| { lock(cpu) }),
        method!(0x30, 4, |cpu| {
            let (this, flags) = (cpu.arg(0), cpu.arg(3));
            let buffer = buffer_mut(cpu, this);
            buffer.playing = true;
            buffer.looping = flags & PLAY_LOOPING != 0;
            DS_OK
        }),
        method!(0x34, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); buffer_mut(cpu, this).position = at as f64; DS_OK }),
        method!(0x3c, 2, |cpu| { let (this, value) = (cpu.arg(0), cpu.arg(1) as i32); buffer_mut(cpu, this).volume = value as f64; DS_OK }),
        method!(0x40, 2, |cpu| { let (this, value) = (cpu.arg(0), cpu.arg(1) as i32); buffer_mut(cpu, this).pan = value as f64; DS_OK }),
        method!(0x44, 2, |cpu| { let (this, value) = (cpu.arg(0), cpu.arg(1)); set_frequency(buffer_mut(cpu, this), value); DS_OK }),
        method!(0x48, 1, |cpu| { let this = cpu.arg(0); buffer_mut(cpu, this).playing = false; DS_OK }),
        method!(0x4c, 5, |_cpu| { DS_OK }),
        method!(0x50, 1, |_cpu| { DS_OK }),
    ]);
    cpu.host.audio.device_vtable = ddraw::build_vtable(cpu, "IDirectSound", 11, &device);
    cpu.host.audio.buffer_vtable = ddraw::build_vtable(cpu, "IDirectSoundBuffer", 21, &buffer);
    open_device(cpu);
}

fn sample_at(cpu: &Cpu, buffer: &Buffer, frame: u32, channel: u32) -> f32 {
    let channel = channel.min(buffer.channels.max(1) - 1);
    let width = buffer.bits / 8;
    let at = buffer.data + (frame * buffer.channels + channel) * width;
    if at + width > buffer.data + buffer.size {
        return 0.0;
    }
    if width == 1 {
        (cpu.r8(at) as f32 - 128.0) / 128.0
    } else {
        cpu.r16(at) as i16 as f32 / 32768.0
    }
}

/// `SetFrequency`: 0 (`DSBFREQUENCY_ORIGINAL`) goes back to the rate the buffer
/// was made for (DSOAL `Buffer::SetFrequency`).
fn set_frequency(buffer: &mut Buffer, value: u32) {
    buffer.frequency = if value == 0 { buffer.native_rate } else { value as f64 };
}

/// The sound between two frames, `frame` counted in fractions (the shared rule:
/// taking the nearest frame mirrors a low-rate sound around its own rate, as
/// Drakan's 11025 Hz cave rumble became a whine at 11 kHz).
fn sample_between(cpu: &Cpu, buffer: &Buffer, frame: f64, frames: f64, channel: u32) -> f32 {
    recomp_host::sound::between(|at| sample_at(cpu, buffer, at, channel), frame, frames, buffer.looping)
}

/// Adds one playing buffer to the mix, and moves its position on. Volume and
/// pan are DirectSound's, as the shared rules apply them.
fn mix_buffer(cpu: &Cpu, buffer: &mut Buffer, mix: &mut [f32], peak: &mut f32) {
    let gain = recomp_host::sound::amplitude(buffer.volume);
    let (left, right) = recomp_host::sound::pan_gains(buffer.pan);
    let (left_gain, right_gain) = (gain * left, gain * right);
    let frame_size = (buffer.channels * buffer.bits / 8).max(1) as f64;
    let step = buffer.frequency / MIX_RATE;
    let frames = buffer.size as f64 / frame_size;
    let mut frame = buffer.position / frame_size;
    for output in mix.chunks_exact_mut(2) {
        if frame >= frames {
            if !buffer.looping {
                buffer.playing = false;
                frame = 0.0;
                break;
            }
            frame -= frames;
        }
        let (left, right) = (sample_between(cpu, buffer, frame, frames, 0), sample_between(cpu, buffer, frame, frames, 1));
        output[0] += left * left_gain;
        output[1] += right * right_gain;
        *peak = peak.max(left.abs());
        frame += step;
    }
    buffer.position = frame * frame_size;
}

fn mix_music(music: &mut Music, volume: u32, mix: &mut [f32], peak: &mut f32) -> bool {
    let step = music.rate / MIX_RATE;
    let level = MUSIC_LEVEL * music_gain(volume);
    for output in mix.chunks_exact_mut(2) {
        while music.samples.len() < music.channels * 2 {
            match music.reader.read_dec_packet_itl() {
                Ok(Some(packet)) => music.samples.extend(packet.iter().map(|&s| s as f32 / 32768.0)),
                _ => return false,
            }
        }
        let left = music.samples[0];
        let right = music.samples[music.channels - 1];
        output[0] += left * level;
        output[1] += right * level;
        *peak = peak.max((left * level / MUSIC_LEVEL).abs());
        music.fraction += step;
        while music.fraction >= 1.0 {
            music.fraction -= 1.0;
            for _ in 0..music.channels {
                music.samples.pop_front();
            }
        }
    }
    true
}

/// The whole frames due since sound was made up to `last`, and the time they
/// reach. The rest of a frame is left for the next round: rounds come hundreds
/// of times a second, and dropping it each time made too little sound, which the
/// device filled with gaps. After a long stall only the last part is made.
fn frames_due(last: Instant, now: Instant) -> (usize, Instant) {
    let seconds = now.duration_since(last).as_secs_f64();
    if seconds > MAX_MIX_SECONDS {
        return ((MAX_MIX_SECONDS * MIX_RATE) as usize, now);
    }
    let frames = (seconds * MIX_RATE) as usize;
    (frames, last + Duration::from_secs_f64(frames as f64 / MIX_RATE))
}

/// What goes to a device that has `queued` frames waiting, when `frames` are
/// new: the frames of silence put ahead, and how many of the oldest new ones
/// are left out. A dry device has already played silence where a long stall's
/// sound belonged, so only the end of it follows: all of it would stay behind
/// as delay.
fn feed(queued: usize, frames: usize) -> (usize, usize) {
    if queued == 0 {
        (CUSHION, frames.saturating_sub(CUSHION))
    } else if queued >= MOST_QUEUED {
        (0, frames)
    } else {
        (0, 0)
    }
}

/// Mixes what time has passed, and sends it to the device if there is one.
pub fn pump(cpu: &mut Cpu) {
    let now = Instant::now();
    let (frames, reached) = frames_due(cpu.host.audio.last_mix, now);
    if frames == 0 {
        return;
    }
    cpu.host.audio.last_mix = reached;
    // The front speakers' pair, which gets everything, and the rear pair,
    // which only 3D sound with four speakers does.
    let mut mix = vec![0f32; frames * 2];
    let mut rear = vec![0f32; frames * 2];
    let mut peak = 0f32;
    let keys: Vec<u32> = cpu.host.audio.buffers.iter().filter(|(_, b)| b.playing && b.data != 0).map(|(k, _)| *k).collect();
    for key in keys {
        let mut buffer = cpu.host.audio.buffers[&key];
        mix_buffer(cpu, &mut buffer, &mut mix, &mut peak);
        cpu.host.audio.buffers.insert(key, buffer);
    }
    super::miles::mix(&mut cpu.host.miles, &mut mix, &mut rear, &mut peak);
    cpu.host.audio.peak = cpu.host.audio.peak.max(peak);
    let mut music_peak = 0f32;
    if let Some(mut music) = cpu.host.audio.music.take() {
        if mix_music(&mut music, cpu.host.audio.music_volume, &mut mix, &mut music_peak) {
            cpu.host.audio.music = Some(music);
        } else if music.track + 1 < music.last_track {
            let (next, last) = (music.track + 1, music.last_track);
            start_track(cpu, next, last);
        } else {
            cpu.host.messages.push_back((MM_MCINOTIFY, MCI_NOTIFY_SUCCESSFUL, MCI_DEVICE));
        }
    }
    cpu.host.audio.peak_music = cpu.host.audio.peak_music.max(music_peak);
    // The game's quality settings, which in the original were the format of
    // the output everything went to.
    cpu.host.miles.bring_down(&mut mix, &mut rear);
    let channels = cpu.host.miles.channels();
    if channels == 4 {
        mix = four(&mix, &rear);
    }
    if let Some(record) = &mut cpu.host.audio.record {
        record.add(channels, &mix);
    }
    // Another speaker setting: a device stream with that many channels.
    if cpu.host.audio.output.as_ref().is_some_and(|output| output.channels != channels) {
        cpu.host.audio.output = None;
        open_stream(&mut cpu.host.audio, channels);
    }
    if let Some(output) = &cpu.host.audio.output {
        for sample in &mut mix {
            *sample = sample.clamp(-1.0, 1.0);
        }
        let channels = channels as usize;
        // A frame is a sample of four bytes for each channel.
        let (silence, left_out) = feed(output.queued_bytes() / (4 * channels), frames);
        if silence > 0 {
            output.put(&vec![0f32; silence * channels]);
        }
        if left_out < frames {
            output.put(&mix[left_out * channels..]);
        }
    }
}

/// The prefix for CD tracks now, from the game's `recompMusic`: the first whose
/// condition holds, or else the one without a condition. Incubation's cutscenes
/// use `music/Track`, whose files hold their speech and sound, and the rest of
/// the game `music/Arack`, as GOG's own CD shim does.
fn music_prefix(cpu: &Cpu) -> Option<&'static str> {
    let music = cpu.host.music;
    let matching = music.iter().find(|(_, address, value)| *address != 0 && cpu.r32(*address) == *value);
    matching.or_else(|| music.iter().find(|(_, address, _)| *address == 0)).map(|(prefix, _, _)| *prefix)
}

/// The prefix's folder and the start of its file names.
fn music_place(cpu: &Cpu, prefix: &str) -> (std::path::PathBuf, String) {
    let (folder, start) = prefix.rsplit_once('/').unwrap_or(("", prefix));
    (cpu.host.folder.join(folder), start.to_lowercase())
}

/// The highest track number any prefix has a file for: the "disc's" track count.
fn track_count(cpu: &Cpu) -> u32 {
    let mut highest = 0;
    for (prefix, _, _) in cpu.host.music {
        let (folder, start) = music_place(cpu, prefix);
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let number = name.strip_prefix(&start).and_then(|rest| rest.strip_suffix(".ogg")).and_then(|digits| digits.parse::<u32>().ok());
            highest = highest.max(number.unwrap_or(0));
        }
    }
    highest
}

/// CD track N is `<prefix>NN.ogg` in the game's folder.
fn start_track(cpu: &mut Cpu, track: u32, last_track: u32) {
    let file = music_prefix(cpu).and_then(|prefix| {
        let (folder, start) = music_place(cpu, prefix);
        let name = format!("{start}{track:02}.ogg");
        if std::env::var_os("RECOMP_TRACE").is_some() {
            println!("  CD track {track} from {prefix}");
        }
        let entries = std::fs::read_dir(&folder).ok()?;
        entries.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(&name)).map(|e| e.path())
    });
    cpu.host.audio.music = file.and_then(|path| {
        let reader = OggStreamReader::new(std::fs::File::open(path).ok()?).ok()?;
        let (channels, rate) = (reader.ident_hdr.audio_channels as usize, reader.ident_hdr.audio_sample_rate as f64);
        Some(Music { reader, samples: VecDeque::new(), channels, rate, fraction: 0.0, track, last_track })
    });
    if cpu.host.audio.music.is_none() {
        cpu.host.messages.push_back((MM_MCINOTIFY, MCI_NOTIFY_SUCCESSFUL, MCI_DEVICE));
    }
}

fn send_command(cpu: &mut Cpu) -> u32 {
    const STATUS_ITEM_MODE: u32 = 4;
    const STATUS_NUMBER_OF_TRACKS: u32 = 3;
    const STATUS_ITEM_FLAG: u32 = 0x100;
    const MODE_STOP: u32 = 526;
    let (command, flags, parameters) = (cpu.arg(1), cpu.arg(2), cpu.arg(3));
    match command {
        MCI_OPEN => cpu.w32(parameters + 4, MCI_DEVICE),
        MCI_PLAY => {
            let (first, last) = (cpu.r32(parameters + 4), cpu.r32(parameters + 8));
            if std::env::var_os("RECOMP_TRACE").is_some() {
                println!("  CD play {first} to {last}");
            }
            start_track(cpu, first, last.max(first + 1));
        }
        MCI_STOP => cpu.host.audio.music = None,
        MCI_STATUS if flags & STATUS_ITEM_FLAG != 0 => {
            let item = cpu.r32(parameters + 8);
            let value = match item {
                STATUS_NUMBER_OF_TRACKS => track_count(cpu),
                STATUS_ITEM_MODE => MODE_STOP,
                _ => 0,
            };
            cpu.w32(parameters + 4, value);
        }
        _ => {}
    }
    0
}

pub fn find_dsound(name: &str) -> Option<GuestFn> {
    table! { name;
        "DirectSoundCreate" 3 |cpu| {
            build_tables(cpu);
            let vtable = cpu.host.audio.device_vtable;
            let at = ddraw::object(cpu, vtable);
            let out = cpu.arg(1);
            cpu.w32(out, at);
            DS_OK
        }
    }
}

/// The mixer's volume, as Windows' volume control applied it: in proportion.
pub(crate) fn music_gain(volume: u32) -> f32 {
    volume.min(MIXER_MAXIMUM) as f32 / MIXER_MAXIMUM as f32
}

const MIXER_MAXIMUM: u32 = 0xffff;
const MIXER_HANDLE: u32 = 0x4d58;
const MIXERR_INVALLINE: u32 = 1024;
const MIXERR_INVALCONTROL: u32 = 1025;
const MMSYSERR_INVALPARAM: u32 = 11;
const COMPONENTTYPE_SRC_COMPACTDISC: u32 = 0x1005;
const CONTROLTYPE_VOLUME: u32 = 0x5003_0001;
const GETLINEINFOF_COMPONENTTYPE: u32 = 3;
const GETLINECONTROLSF_ONEBYTYPE: u32 = 2;
const CD_LINE: u32 = 0x0001_0000;
const CD_VOLUME: u32 = 1;

/// One mixer with a CD audio line, whose volume control sets how loud the
/// music plays. Games such as Incubation set their music volume there, since
/// CD audio went from the drive to the sound card by cable, not through the
/// program. Other lines don't exist, and the game falls back or gives up.
fn mixer_line_info(cpu: &mut Cpu) -> u32 {
    let (line, flags) = (cpu.arg(1), cpu.arg(2));
    if flags & 0xf != GETLINEINFOF_COMPONENTTYPE || cpu.r32(line + 24) != COMPONENTTYPE_SRC_COMPACTDISC {
        return MIXERR_INVALLINE;
    }
    cpu.w32(line + 12, CD_LINE);
    cpu.w32(line + 28, 2); // Channels.
    cpu.w32(line + 32, 0); // Connections.
    cpu.w32(line + 36, 1); // Controls.
    0
}

fn mixer_line_controls(cpu: &mut Cpu) -> u32 {
    const CONTROL_SIZE: u32 = 0x94;
    let (controls, flags) = (cpu.arg(1), cpu.arg(2));
    let wanted = cpu.r32(controls + 8);
    if flags & 0xf != GETLINECONTROLSF_ONEBYTYPE || cpu.r32(controls + 4) != CD_LINE || wanted != CONTROLTYPE_VOLUME {
        return MIXERR_INVALCONTROL;
    }
    if cpu.r32(controls + 16) < CONTROL_SIZE {
        return MMSYSERR_INVALPARAM;
    }
    let control = cpu.r32(controls + 20);
    for offset in (0..CONTROL_SIZE).step_by(4) {
        cpu.w32(control + offset, 0);
    }
    cpu.w32(control, CONTROL_SIZE);
    cpu.w32(control + 4, CD_VOLUME);
    cpu.w32(control + 8, CONTROLTYPE_VOLUME);
    for (offset, text) in [(20u32, &b"CD Volume"[..]), (36, &b"CD Audio Volume"[..])] {
        for (index, byte) in text.iter().enumerate() {
            cpu.w8(control + offset + index as u32, *byte);
        }
    }
    cpu.w32(control + 104, MIXER_MAXIMUM); // Bounds: 0 to the maximum.
    cpu.w32(control + 124, MIXER_MAXIMUM); // Steps.
    0
}

/// Reads or writes the CD volume, the same for every channel asked for.
fn mixer_control_details(cpu: &mut Cpu, set: bool) -> u32 {
    let details = cpu.arg(1);
    if cpu.r32(details + 4) != CD_VOLUME {
        return MIXERR_INVALCONTROL;
    }
    let (channels, values) = (cpu.r32(details + 8).max(1), cpu.r32(details + 20));
    if set {
        let volume = cpu.r32(values).min(MIXER_MAXIMUM);
        cpu.host.audio.music_volume = volume;
        println!("  music volume {volume}");
    } else {
        let volume = cpu.host.audio.music_volume;
        for channel in 0..channels {
            cpu.w32(values + channel * 4, volume);
        }
    }
    0
}

pub fn find_mci(name: &str) -> Option<GuestFn> {
    table! { name;
        "mciSendCommandA" 4 |cpu| { send_command(cpu) }
        "mixerGetNumDevs" 0 |_cpu| { 1 }
        "mixerOpen" 5 |cpu| {
            let (out, device) = (cpu.arg(0), cpu.arg(1));
            if device != 0 { MMSYSERR_INVALPARAM } else { cpu.w32(out, MIXER_HANDLE); 0 }
        }
        "mixerClose" 1 |_cpu| { 0 }
        "mixerGetLineInfoA" 3 |cpu| { mixer_line_info(cpu) }
        "mixerGetLineControlsA" 3 |cpu| { mixer_line_controls(cpu) }
        "mixerGetControlDetailsA" 3 |cpu| { mixer_control_details(cpu, false) }
        "mixerSetControlDetails" 3 |cpu| { mixer_control_details(cpu, true) }
    }
}

#[cfg(test)]
mod tests {
    use super::{feed, four, frames_due, music_gain, Recording, CUSHION, MAX_MIX_SECONDS, MIX_RATE, MOST_QUEUED};
    use std::time::{Duration, Instant};

    #[test]
    fn a_buffer_and_its_samples_are_freed_at_its_last_release() {
        let mut cpu = crate::cpu::test_cpu();
        let (buffer, data) = (cpu.allocate(8), cpu.allocate(100));
        cpu.host.audio.buffers.insert(buffer, super::Buffer { data, size: 100, references: 1, ..super::Buffer::default() });
        assert_eq!(super::add_ref_buffer(&mut cpu, buffer), 2);
        assert_eq!(super::release_buffer(&mut cpu, buffer), 1);
        assert!(!cpu.host.quarantine.contains(&data));
        assert_eq!(super::release_buffer(&mut cpu, buffer), 0);
        assert!(cpu.host.audio.buffers.is_empty());
        assert!(cpu.host.quarantine.contains(&data) && cpu.host.quarantine.contains(&buffer));
        // A late Release finds nothing and frees nothing twice.
        assert_eq!(super::release_buffer(&mut cpu, buffer), 0);
        assert_eq!(cpu.host.audio.freed, 1);
        assert_eq!(super::add_ref_buffer(&mut cpu, buffer), 1);
    }

    #[test]
    fn frequent_rounds_make_all_the_sound_that_is_due() {
        let start = Instant::now();
        let (mut last, mut made) = (start, 0);
        // Ten seconds of rounds 1.23 ms apart.
        for round in 1..=8130u64 {
            let (frames, reached) = frames_due(last, start + Duration::from_micros(round * 1230));
            made += frames;
            last = reached;
        }
        let due = (8130.0 * 0.00123 * MIX_RATE) as usize;
        assert!(made <= due && due - made <= 1, "{made} of {due}");
    }

    #[test]
    fn a_long_stall_makes_only_its_last_part() {
        let start = Instant::now();
        let now = start + Duration::from_secs(3);
        assert_eq!(frames_due(start, now), ((MAX_MIX_SECONDS * MIX_RATE) as usize, now));
    }

    #[test]
    fn a_dry_device_gets_a_reserve_and_a_full_one_no_more() {
        assert_eq!(feed(0, 44), (CUSHION, 0));
        assert_eq!(feed(1000, 44), (0, 0));
        assert_eq!(feed(MOST_QUEUED, 44), (0, 44));
        // After a stall, only the end of what is new follows the reserve.
        assert_eq!(feed(0, 11_025), (CUSHION, 11_025 - CUSHION));
    }

    #[test]
    fn a_wav_keeps_the_eight_bit_levels() {
        let mut recording = Recording::default();
        recording.add(2, &[3.0 / 128.0, -1.0, 1.0, 0.0]);
        let file = recording.wav();
        assert_eq!((&file[..4], file.len(), file[22]), (&b"RIFF"[..], 44 + 8, 2));
        let samples: Vec<i16> = file[44..].chunks(2).map(|pair| i16::from_le_bytes([pair[0], pair[1]])).collect();
        assert_eq!(samples, [3 * 256, -32768, 32767, 0]);
    }

    #[test]
    fn four_speakers_are_front_then_rear_in_each_frame() {
        let mix = four(&[0.1, 0.2, 0.3, 0.4], &[0.5, 0.6, 0.7, 0.8]);
        assert_eq!(mix, [0.1, 0.2, 0.5, 0.6, 0.3, 0.4, 0.7, 0.8]);
        let mut recording = Recording::default();
        recording.add(2, &[0.0; 4]);
        // Another number of channels starts again.
        recording.add(4, &mix);
        assert_eq!((recording.channels, recording.samples.len()), (4, 8));
        assert_eq!(recording.wav()[22], 4);
    }

    #[test]
    fn set_frequency_zero_goes_back_to_the_rate_the_sound_was_made_for() {
        let mut buffer = super::Buffer { frequency: 22_050.0, native_rate: 22_050.0, ..super::Buffer::default() };
        super::set_frequency(&mut buffer, 30_000);
        assert_eq!(buffer.frequency, 30_000.0);
        super::set_frequency(&mut buffer, 0);
        assert_eq!(buffer.frequency, 22_050.0);
    }

    #[test]
    fn a_low_rate_buffer_has_no_mirror_tone_near_its_rate() {
        // A 200 Hz hum made for 11025 Hz: held samples put a copy at 10825 Hz
        // only 35 dB down (Drakan's cave whine). The shared measurement.
        use recomp_host::sound::measure;
        let mut cpu = crate::cpu::test_cpu();
        let tone = measure::tone(200.0, 11_025.0);
        let frames = tone.len() as u32;
        let data = cpu.allocate(frames * 2);
        for (frame, value) in tone.iter().enumerate() {
            cpu.w16(data + frame as u32 * 2, *value as u16);
        }
        let mut buffer = super::Buffer { data, size: frames * 2, channels: 1, bits: 16, frequency: 11_025.0, native_rate: 11_025.0, playing: true, looping: true, ..super::Buffer::default() };
        let mut mix = vec![0f32; 44_100 * 2];
        let mut peak = 0f32;
        super::mix_buffer(&cpu, &mut buffer, &mut mix, &mut peak);
        let left: Vec<f32> = mix.iter().step_by(2).copied().collect();
        let below = measure::mirror_below(&left, 200.0, 11_025.0, MIX_RATE);
        assert!(below < -55.0, "the mirror tone is only {below:.1} dB below the hum");
        // A volume of -600 is half, and a pan to the right quietens the left only.
        let mut ramp = super::Buffer { data, size: 4, channels: 1, bits: 16, frequency: 22_050.0, volume: -600.0, pan: 2000.0, playing: true, ..super::Buffer::default() };
        cpu.w16(data, 0);
        cpu.w16(data + 2, 16384);
        let mut short = vec![0f32; 4];
        super::mix_buffer(&cpu, &mut ramp, &mut short, &mut peak);
        let half = recomp_host::sound::amplitude(-600.0);
        let expected = [0.0, 0.0, 0.25 * half * 0.1, 0.25 * half];
        for (got, want) in short.iter().zip(expected) {
            assert!((got - want).abs() < 1e-6, "{short:?}");
        }
    }

    #[test]
    fn mixer_volume_scales_music_in_proportion() {
        assert_eq!(music_gain(0), 0.0);
        assert_eq!(music_gain(0xffff), 1.0);
        assert_eq!(music_gain(0x1_0000), 1.0);
        assert!((music_gain(25000) - 0.381).abs() < 0.001);
    }
}
