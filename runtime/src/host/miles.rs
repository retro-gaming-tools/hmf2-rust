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
//! samples (the engine's positional sound, through a provider named "Miles
//! Fast 2D Positional Audio", which the engine's `s_milesdriver software`
//! accepts) get a volume from their distance to the listener and a pan from
//! their direction, as Miles' own 2D positional provider did.
//!
//! Estimates, to compare with the original: volumes 0..127 are taken as
//! linear, distance falloff is min/distance beyond the minimum distance and
//! silence beyond the maximum, and "right" is up × forward (Miles' left-handed
//! coordinates). `MASTER_LEVEL` keeps the sum of many samples from clipping.

use crate::cpu::{Cpu, GuestFn};
use std::collections::HashMap;
use std::sync::Arc;

/// The handle `LoadLibrary` gives for `mss32.dll`. Never read as memory.
pub const MODULE: u32 = 0x7e10_0000;
const MIX_RATE: f64 = 44_100.0;
const MASTER_LEVEL: f32 = 0.6;
const LISTENER: u32 = 0x7f00_0001;
const PROVIDER: u32 = 0x7f00_0002;
const PROVIDER_NAME: &str = "Miles Fast 2D Positional Audio";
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
}

impl Default for Sample {
    fn default() -> Sample {
        Sample { sound: None, status: SMP_DONE, position: 0.0, loops: 1, loop_start: 0.0, loop_end: None, volume: 1.0, pan: 0.5, three_d: false, place: [0.0; 3], near: 1.0, far: 1.0e9 }
    }
}

pub struct Miles {
    samples: HashMap<u32, Sample>,
    next: u32,
    listener: [f32; 3],
    forward: [f32; 3],
    up: [f32; 3],
    master: f32,
    cache: HashMap<(u32, u32, u64), Sound>,
    /// The guest's copies of the texts it asks for.
    error_text: u32,
    provider_name: u32,
}

impl Default for Miles {
    fn default() -> Miles {
        Miles {
            samples: HashMap::new(),
            next: FIRST_SAMPLE,
            listener: [0.0; 3],
            forward: [0.0, 0.0, 1.0],
            up: [0.0, 1.0, 0.0],
            master: 1.0,
            cache: HashMap::new(),
            error_text: 0,
            provider_name: 0,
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
    let to = [0, 1, 2].map(|i| sample.place[i] - miles.listener[i]);
    let distance = (to[0] * to[0] + to[1] * to[1] + to[2] * to[2]).sqrt();
    if distance > sample.far {
        return (0.0, 0.0);
    }
    let falloff = if distance <= sample.near { 1.0 } else { sample.near / distance };
    let (f, u) = (miles.forward, miles.up);
    let right = [u[1] * f[2] - u[2] * f[1], u[2] * f[0] - u[0] * f[2], u[0] * f[1] - u[1] * f[0]];
    let length = (right[0] * right[0] + right[1] * right[1] + right[2] * right[2]).sqrt().max(1e-6);
    let side = if distance > 1e-3 { (to[0] * right[0] + to[1] * right[1] + to[2] * right[2]) / (distance * length) } else { 0.0 };
    // Fully to one side keeps a third on the other, as a 2D positional mix did.
    let pan = 0.5 + side.clamp(-1.0, 1.0) * 0.5;
    let level = level * falloff;
    let left = (1.0 - pan * 2.0 / 3.0).min(1.0) * level;
    let right = (1.0 - (1.0 - pan) * 2.0 / 3.0).min(1.0) * level;
    (left, right)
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

/// Adds every playing sample to the mix (stereo at 44100 Hz).
pub fn mix(miles: &mut Miles, mix: &mut [f32], peak: &mut f32) {
    let handles: Vec<u32> = miles.samples.iter().filter(|(_, s)| s.status == SMP_PLAYING).map(|(h, _)| *h).collect();
    for handle in handles {
        let mut sample = miles.samples[&handle].clone();
        let Some(sound) = sample.sound.clone() else { continue };
        let (left_gain, right_gain) = gains(miles, &sample);
        let frames = sound.frames() as f64;
        let step = sound.rate / MIX_RATE;
        let last = sound.channels - 1;
        let (start, end) = loop_span(&sample, frames);
        for output in mix.chunks_exact_mut(2) {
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
            let at = sample.position as usize * sound.channels;
            let (left, right) = (sound.samples[at], sound.samples[at + last]);
            output[0] += left * left_gain;
            output[1] += right * right_gain;
            *peak = peak.max(left.abs());
            sample.position += step;
        }
        miles.samples.insert(handle, sample);
    }
}

fn find(name: &str) -> Option<GuestFn> {
    super::table! { name;
        "_AIL_startup@0" 0 |_cpu| { 1 }
        "_AIL_shutdown@0" 0 |cpu| { cpu.host.miles.samples.clear(); 0 }
        "_AIL_set_preference@8" 2 |_cpu| { 0 }
        "_AIL_last_error@0" 0 |cpu| { text(cpu, |m| &mut m.error_text, "") }
        "_AIL_waveOutOpen@16" 4 |cpu| {
            const DRIVER: u32 = 0x7f00_0010;
            let (driver, wave) = (cpu.arg(0), cpu.arg(1));
            if driver != 0 { cpu.w32(driver, DRIVER); }
            if wave != 0 { cpu.w32(wave, 0); }
            super::audio::open_device(cpu);
            0
        }
        "_AIL_waveOutClose@4" 1 |_cpu| { 0 }
        "_AIL_digital_configuration@16" 4 |cpu| {
            let (rate, format, text) = (cpu.arg(1), cpu.arg(2), cpu.arg(3));
            if rate != 0 { cpu.w32(rate, MIX_RATE as u32); }
            if format != 0 { cpu.w32(format, 3); } // 16-bit stereo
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

        "_AIL_enumerate_3D_providers@12" 3 |cpu| {
            let (next, provider, name) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
            if cpu.r32(next) != 0 {
                return 0;
            }
            cpu.w32(next, 1);
            cpu.w32(provider, PROVIDER);
            let text = text(cpu, |m| &mut m.provider_name, PROVIDER_NAME);
            cpu.w32(name, text);
            1
        }
        "_AIL_open_3D_provider@4" 1 |_cpu| { 0 }
        "_AIL_close_3D_provider@4" 1 |_cpu| { 0 }
        "_AIL_3D_provider_attribute@12" 3 |cpu| {
            let (name, value) = (cpu.string(cpu.arg(1)), cpu.arg(2));
            if value != 0 {
                cpu.w32(value, if name == "Maximum supported samples" { MAX_SAMPLES } else { 0 });
            }
            0
        }
        "_AIL_set_3D_provider_preference@12" 3 |_cpu| { 0 }
        "_AIL_set_3D_speaker_type@8" 2 |_cpu| { 0 }
        "_AIL_set_3D_room_type@8" 2 |_cpu| { 0 }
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
        "_AIL_set_3D_sample_effects_level@8" 2 |_cpu| { 0 }
        "_AIL_set_3D_sample_obstruction@8" 2 |_cpu| { 0 }
        "_AIL_set_3D_sample_occlusion@8" 2 |_cpu| { 0 }
        "_AIL_set_3D_sample_preference@12" 3 |_cpu| { 0 }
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

    #[test]
    fn a_loop_starts_again_at_its_block_start() {
        // Four frames at the mix rate, looping from frame 2 to the end, for ever.
        let sound = Sound { samples: Arc::new(vec![0.1, 0.2, 0.3, 0.4]), channels: 1, rate: MIX_RATE };
        let sample = Sample { sound: Some(sound), status: SMP_PLAYING, loops: 0, loop_start: 2.0, volume: 1.0, ..Sample::default() };
        let mut miles = Miles::default();
        miles.samples.insert(FIRST_SAMPLE, sample.clone());
        let mut out = vec![0.0; 16];
        let mut peak = 0.0;
        mix(&mut miles, &mut out, &mut peak);
        let played: Vec<f32> = out.chunks(2).map(|frame| frame[0] / (MASTER_LEVEL * 0.5 * 2.0)).collect();
        let expected = [0.1, 0.2, 0.3, 0.4, 0.3, 0.4, 0.3, 0.4];
        for (got, want) in played.iter().zip(expected) {
            assert!((got - want).abs() < 1e-5, "{played:?}");
        }
        // Played once, it ends at the sound's end, not at the block.
        let mut once = Miles::default();
        once.samples.insert(FIRST_SAMPLE, Sample { loops: 1, ..sample });
        mix(&mut once, &mut [0.0; 16], &mut peak);
        assert_eq!(once.samples[&FIRST_SAMPLE].status, SMP_DONE);
    }
}
