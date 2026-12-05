//! The speaker test: beeps on each of four speakers in turn, written straight
//! into its channel, so they test the way to that speaker and nothing else.
//! Then a noise that OpenAL Soft carries once round the listener, which tests
//! the 3D renderer from the library to the speakers.

use crate::{Layout, Renderer, Sound, RATE};

/// The speakers, in the order of a quad frame's samples.
pub const SPEAKERS: [&str; 4] = ["Front left", "Front right", "Rear left", "Rear right"];

const SPEAKER_FRAMES: u64 = RATE as u64 * 3 / 2;
const CIRCLE_FRAMES: u64 = RATE as u64 * 6;
const GAP_FRAMES: u64 = RATE as u64 / 2;
/// A beep and the silence after it.
const BEEP_PERIOD: u64 = RATE as u64 / 2;
const BEEP_FRAMES: u64 = RATE as u64 * 7 / 20;
const BEEP_FADE: u64 = RATE as u64 / 200;
const BEEP_PITCH: f64 = 440.0;
const LEVEL: f32 = 0.35;
/// How often the circling sound is moved.
const STEP_FRAMES: u64 = 512;
/// Where the circle starts: at the front left speaker, in degrees from ahead.
const CIRCLE_START: f32 = -45.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    /// Beeps on one speaker, an index into `SPEAKERS`.
    Speaker(usize),
    /// The circling noise, at this many degrees clockwise from straight ahead.
    Circle(f32),
    Pause,
}

/// How long one round lasts.
pub fn round_frames(circle: bool) -> u64 {
    4 * (SPEAKER_FRAMES + GAP_FRAMES) + if circle { CIRCLE_FRAMES + GAP_FRAMES } else { 0 }
}

/// What plays at a frame, and for how many more frames. The test goes round
/// and round.
pub fn phase_at(frame: u64, circle: bool) -> (Phase, u64) {
    let at = frame % round_frames(circle);
    let slot = SPEAKER_FRAMES + GAP_FRAMES;
    if at < 4 * slot {
        let (speaker, within) = ((at / slot) as usize, at % slot);
        return if within < SPEAKER_FRAMES { (Phase::Speaker(speaker), SPEAKER_FRAMES - within) } else { (Phase::Pause, slot - within) };
    }
    let within = at - 4 * slot;
    if within < CIRCLE_FRAMES {
        let degrees = CIRCLE_START + 360.0 * within as f32 / CIRCLE_FRAMES as f32;
        (Phase::Circle(degrees), CIRCLE_FRAMES - within)
    } else {
        (Phase::Pause, CIRCLE_FRAMES + GAP_FRAMES - within)
    }
}

/// The place one unit from the listener, `degrees` clockwise from ahead.
fn place(degrees: f32) -> [f32; 3] {
    let angle = degrees.to_radians();
    [angle.sin(), 0.0, -angle.cos()]
}

/// A beep's sample at a frame of a speaker's phase.
fn beep(within: u64) -> f32 {
    let at = within % BEEP_PERIOD;
    if at >= BEEP_FRAMES {
        return 0.0;
    }
    let fade = (at.min(BEEP_FRAMES - at) as f32 / BEEP_FADE as f32).min(1.0);
    let wave = (std::f64::consts::TAU * BEEP_PITCH * at as f64 / RATE as f64).sin() as f32;
    wave * fade * LEVEL
}

/// Short bursts of noise, which the ear places better than a tone.
fn noise() -> Vec<i16> {
    let mut seed: u32 = 0x1234_5678;
    let length = RATE as usize / 5;
    let burst = length * 3 / 5;
    (0..length)
        .map(|at| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            if at < burst { ((seed >> 16) as i16) / 3 } else { 0 }
        })
        .collect()
}

pub struct SpeakerTest {
    circle: Result<(Renderer, Sound), String>,
    frame: u64,
}

impl SpeakerTest {
    /// Opens the 3D renderer too. Without it the four speakers are still tested.
    pub fn new() -> SpeakerTest {
        let circle = Renderer::open(Layout::Quad).and_then(|mut renderer| {
            let sound = renderer.play(&noise(), RATE, true)?;
            Ok((renderer, sound))
        });
        SpeakerTest { circle, frame: 0 }
    }

    /// OpenAL's version, or why there's no 3D renderer.
    pub fn renderer(&self) -> Result<String, String> {
        match &self.circle {
            Ok((renderer, _)) => Ok(renderer.version()),
            Err(problem) => Err(problem.clone()),
        }
    }

    pub fn has_circle(&self) -> bool {
        self.circle.is_ok()
    }

    /// Fills `out`, interleaved quad frames, with the test's next part.
    pub fn fill(&mut self, out: &mut [f32]) {
        let circle = self.has_circle();
        let mut rest = out;
        while !rest.is_empty() {
            let (phase, left) = phase_at(self.frame, circle);
            let frames = left.min(STEP_FRAMES).min(rest.len() as u64 / 4);
            if frames == 0 {
                rest.fill(0.0);
                return;
            }
            let (now, later) = rest.split_at_mut(frames as usize * 4);
            now.fill(0.0);
            match phase {
                Phase::Speaker(speaker) => {
                    let within = SPEAKER_FRAMES - left;
                    for (index, frame) in now.chunks_exact_mut(4).enumerate() {
                        frame[speaker] = beep(within + index as u64);
                    }
                }
                Phase::Circle(degrees) => {
                    if let Ok((renderer, sound)) = &mut self.circle {
                        renderer.place(*sound, place(degrees));
                        renderer.render(now);
                    }
                }
                Phase::Pause => {}
            }
            self.frame += frames;
            rest = later;
        }
    }
}

impl Default for SpeakerTest {
    fn default() -> SpeakerTest {
        SpeakerTest::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The loudest sample of each channel.
    fn peaks(samples: &[f32]) -> [f32; 4] {
        let mut peaks = [0.0f32; 4];
        for frame in samples.chunks_exact(4) {
            for (peak, sample) in peaks.iter_mut().zip(frame) {
                *peak = peak.max(sample.abs());
            }
        }
        peaks
    }

    #[test]
    fn a_round_names_each_speaker_in_turn_and_then_circles() {
        let slot = SPEAKER_FRAMES + GAP_FRAMES;
        for speaker in 0..4 {
            assert_eq!(phase_at(speaker as u64 * slot, true).0, Phase::Speaker(speaker));
            assert_eq!(phase_at(speaker as u64 * slot + SPEAKER_FRAMES, true).0, Phase::Pause);
        }
        assert_eq!(phase_at(4 * slot, true).0, Phase::Circle(CIRCLE_START));
        assert_eq!(phase_at(4 * slot, false).0, Phase::Speaker(0), "with no renderer the next round starts");
        assert_eq!(phase_at(round_frames(true), true).0, Phase::Speaker(0));
    }

    #[test]
    fn the_circle_goes_clockwise_from_the_front_left() {
        let [x, _, z] = place(CIRCLE_START);
        assert!(x < 0.0 && z < 0.0, "front left");
        let [x, _, z] = place(CIRCLE_START + 90.0);
        assert!(x > 0.0 && z < 0.0, "then front right");
        let [x, _, z] = place(CIRCLE_START + 180.0);
        assert!(x > 0.0 && z > 0.0, "then rear right");
    }

    #[test]
    fn each_speakers_beeps_stay_in_its_channel() {
        let mut test = SpeakerTest { circle: Err("none".to_string()), frame: 0 };
        for speaker in 0..4 {
            let mut out = vec![1.0; (SPEAKER_FRAMES + GAP_FRAMES) as usize * 4];
            test.fill(&mut out);
            let peaks = peaks(&out);
            for (channel, peak) in peaks.iter().enumerate() {
                if channel == speaker {
                    assert!(*peak > 0.3, "speaker {speaker} is heard: {peaks:?}");
                } else {
                    assert_eq!(*peak, 0.0, "speaker {speaker} alone: {peaks:?}");
                }
            }
        }
    }

    /// Needs OpenAL Soft, which the build image of a port with 3D sound has.
    /// One test, since OpenAL's current context belongs to the whole process.
    #[test]
    fn openal_soft_renders_a_sound_toward_its_speaker() {
        let mut renderer = Renderer::open(Layout::Quad).expect("OpenAL Soft with a quad loopback device");
        assert!(renderer.version().contains("ALSOFT"), "{}", renderer.version());
        let sound = renderer.play(&noise(), RATE, true).expect("a looping sound");
        for (speaker, degrees) in [(0, -45.0), (1, 45.0), (2, -135.0), (3, 135.0)] {
            renderer.place(sound, place(degrees));
            // The first block is the way there from the last place.
            let mut out = vec![0.0; RATE as usize / 5 * 4];
            renderer.render(&mut out);
            renderer.render(&mut out);
            let peaks = peaks(&out);
            assert!(peaks[speaker] > 0.05, "{}: {peaks:?}", SPEAKERS[speaker]);
            for (channel, peak) in peaks.iter().enumerate() {
                assert!(channel == speaker || *peak < peaks[speaker], "{} loudest: {peaks:?}", SPEAKERS[speaker]);
            }
        }
        renderer.stop(sound);
        drop(renderer);
        streams_come_out_as_they_went_in();
    }

    /// Part of the test above, since there's one OpenAL context at a time.
    fn streams_come_out_as_they_went_in() {
        use crate::Playback;
        use std::sync::Arc;
        let mut renderer = Renderer::open(Layout::Stereo).expect("a stereo loopback device");
        // At the mix's own rate nothing is resampled: each side comes out as the
        // sound times its gain.
        let ramp: Vec<f32> = (0..2000).map(|at| (at % 100) as f32 / 200.0).collect();
        let playback = Playback { samples: Arc::new(ramp.clone()), channels: 1, position: 0, loops: 1, span: (0, ramp.len()), gains: [0.25, 1.0] };
        let stream = renderer.stream(playback.clone(), RATE).expect("a stream");
        let check = |out: &[f32], from: usize, gains: [f32; 2], what: &str| {
            for (at, frame) in out.chunks_exact(2).enumerate() {
                let sample = ramp.get(from + at).copied().unwrap_or(0.0);
                assert!((frame[0] - sample * gains[0]).abs() < 1e-3 && (frame[1] - sample * gains[1]).abs() < 1e-3, "{what}, frame {}: {frame:?} of {sample}", from + at);
            }
        };
        let mut out = vec![0.0; 600 * 2];
        renderer.render(&mut out);
        check(&out, 0, [0.25, 1.0], "as it went in");
        // New levels reach the frames not yet taken, a few after these.
        renderer.set_gains(stream, [1.0, 0.5]);
        renderer.render(&mut out);
        check(&out[100 * 2..], 700, [1.0, 0.5], "with new levels");
        // To its end, then silence.
        let mut rest = vec![0.0; 1000 * 2];
        renderer.render(&mut rest);
        check(&rest, 1200, [1.0, 0.5], "to its end");
        // Closed in the middle, it gives nothing after the few frames it had taken.
        let again = renderer.stream(playback.clone(), RATE).expect("another stream");
        renderer.render(&mut out);
        renderer.close(again);
        for _ in 0..3 {
            renderer.render(&mut out);
            assert!(out[64 * 2..].iter().all(|&sample| sample == 0.0), "closed");
        }
        renderer.close(stream);
        // Half the rate lasts twice as long.
        renderer.stream(playback, RATE / 2).expect("a stream at half the rate");
        let mut long = vec![0.0; 3900 * 2];
        renderer.render(&mut long);
        assert!(long[3890 * 2..].iter().any(|&sample| sample != 0.0), "still playing near twice its frames");
        renderer.render(&mut long);
        assert!(long[200 * 2..].iter().all(|&sample| sample == 0.0), "over after them");
        // A renderer dropped with streams open and closed frees them.
        let playback = Playback { samples: Arc::new(vec![0.1; 4]), channels: 1, position: 0, loops: 0, span: (0, 4), gains: [1.0; 2] };
        renderer.stream(playback.clone(), RATE).expect("an endless stream");
        let closed = renderer.stream(playback, RATE).expect("a second one");
        renderer.close(closed);
    }
}
