//! The speaker test (the launcher's advanced page, or `--speaker-test`): beeps
//! on each of four speakers in turn, then a noise OpenAL Soft carries once round
//! the listener (`recomp-audio3d`). The page lights the speaker that should be
//! heard, and what the sound device offers goes to `<program>.log`.

use super::*;
use crate::host::audio::Output;
use recomp_audio3d::speaker_test::{phase_at, Phase, SpeakerTest, SPEAKERS};
use recomp_audio3d::RATE;

/// Frames put in the stream at a time, and how far ahead of the device.
const CHUNK: usize = 735;
const AHEAD_BYTES: usize = RATE as usize / 8 * FRAME_BYTES;
const FRAME_BYTES: usize = 4 * std::mem::size_of::<f32>();
const PANEL: [f32; 4] = [MARGIN, 36.0, WIDTH - 2.0 * MARGIN, 182.0];
/// The speakers' places on the page, in `SPEAKERS`' order: as in the room,
/// with the listener in the middle.
const BOXES: [[f32; 4]; 4] = [[34.0, 122.0, 100.0, 20.0], [186.0, 122.0, 100.0, 20.0], [34.0, 184.0, 100.0, 20.0], [186.0, 184.0, 100.0, 20.0]];

fn say(text: &str) {
    println!("speaker test: {text}");
    crate::runlog::line(&format!("speaker test: {text}"));
}

fn renderer_line(test: &SpeakerTest) -> String {
    match test.renderer() {
        Ok(version) => format!("3D: OpenAL {version}"),
        Err(problem) => format!("No 3D sound: {problem}"),
    }
}

/// The speaker nearest to a direction of the circling noise.
fn nearest(degrees: f32) -> usize {
    // Clockwise from ahead: front right, rear right, rear left, front left.
    [1, 3, 2, 0][(degrees.rem_euclid(360.0) / 90.0) as usize % 4]
}

/// The speaker to light at a frame, and the line under the title.
fn showing(frame: u64, circle: bool) -> (Option<usize>, String) {
    match phase_at(frame, circle).0 {
        Phase::Speaker(speaker) => (Some(speaker), format!("Beeps: {}", SPEAKERS[speaker])),
        Phase::Circle(degrees) => (Some(nearest(degrees)), "Noise going round, clockwise".to_string()),
        Phase::Pause => (None, String::new()),
    }
}

fn page(sdl: &Sdl, game: &Game, lines: &[(String, bool)], frame: u64, circle: bool, leave: &str) {
    sdl.background();
    sdl.header(&game.title.to_uppercase(), game.version);
    sdl.panel(PANEL, false);
    let left = MARGIN + 4.0;
    sdl.write(left, PANEL[1] + 6.0, "Speaker test", theme().value);
    let mut y = PANEL[1] + 20.0;
    for (line, bad) in lines {
        for part in wrap(line, SMALL_LONGEST).into_iter().take(2) {
            sdl.write_small(left, y, &part, if *bad { theme().bad } else { theme().text });
            y += 8.0;
        }
    }
    let (lit, doing) = showing(frame, circle);
    sdl.write_small((WIDTH - doing.len() as f32 * CHARACTER * SMALL) / 2.0, 108.0, &doing, theme().value);
    for (speaker, area) in BOXES.iter().enumerate() {
        let chosen = lit == Some(speaker);
        sdl.panel(*area, chosen);
        let label = SPEAKERS[speaker];
        let [x, y, width, height] = *area;
        sdl.write_small(x + (width - label.len() as f32 * CHARACTER * SMALL) / 2.0, y + (height - CHARACTER * SMALL) / 2.0, label, theme().text);
    }
    sdl.write_small((WIDTH - 3.0 * CHARACTER * SMALL) / 2.0, 160.0, "You", theme().dim);
    let hint = format!("Esc, B or a click: {leave}");
    sdl.write_small((WIDTH - hint.len() as f32 * CHARACTER * SMALL) / 2.0, HEIGHT - 14.0, &hint, theme().dim);
}

/// With no device (`RECOMP_HEADLESS`): one round, each part's loudest samples.
fn headless(mut test: SpeakerTest) -> i32 {
    let circle = test.has_circle();
    let mut frame = 0;
    while frame < recomp_audio3d::speaker_test::round_frames(circle) {
        let (phase, left) = phase_at(frame, circle);
        // The circle in four quarters, each from one speaker to the next.
        let frames = match phase {
            Phase::Circle(_) => left.min(RATE as u64 * 3 / 2),
            _ => left,
        };
        let mut out = vec![0.0f32; frames as usize * 4];
        test.fill(&mut out);
        let mut peaks = [0.0f32; 4];
        for samples in out.chunks_exact(4) {
            for (peak, sample) in peaks.iter_mut().zip(samples) {
                *peak = peak.max(sample.abs());
            }
        }
        let name = match phase {
            Phase::Speaker(speaker) => format!("beeps on {}", SPEAKERS[speaker]),
            Phase::Circle(degrees) => format!("noise from {degrees:.0} degrees"),
            Phase::Pause => String::new(),
        };
        if !name.is_empty() {
            say(&format!("{name}: peaks {:.2} {:.2} {:.2} {:.2}", peaks[0], peaks[1], peaks[2], peaks[3]));
        }
        frame += frames;
    }
    if circle { 0 } else { 1 }
}

/// `--speaker-test`: the test in its own window, until the player leaves it.
/// Returns the exit code.
pub fn run(game: &Game) -> i32 {
    if std::env::var_os("RECOMP_HEADLESS").is_some() {
        let test = SpeakerTest::new();
        say(&renderer_line(&test));
        return headless(test);
    }
    let _ = THEME.set(Theme::parse(game.theme));
    let Some(sdl) = Sdl::open(game) else {
        say(&format!("no window: {}", sdl_error()));
        return 1;
    };
    play(&sdl, game, "quit");
    sdl.close();
    0
}

/// Plays the test in an open window until the player leaves it, which the
/// page's hint calls `leave`.
pub(super) fn play(sdl: &Sdl, game: &Game, leave: &str) {
    let mut test = SpeakerTest::new();
    let renderer = renderer_line(&test);
    say(&renderer);
    let circle = test.has_circle();
    let output = Output::open(4);
    let mut lines = Vec::new();
    match &output {
        Ok(output) => {
            say(&output.describe());
            lines.push((format!("Device: {} ({})", output.device, output.driver), false));
            match output.offered {
                Some((channels, _)) if channels < 4 => lines.push((format!("The system offers {channels} channels: rear speakers need 4 or more."), true)),
                Some((channels, rate)) => lines.push((format!("The system offers {channels} channels at {rate} Hz."), false)),
                None => lines.push(("The system didn't say how many channels it offers.".to_string(), false)),
            }
        }
        Err(problem) => {
            say(problem);
            lines.push((problem.clone(), true));
        }
    }
    lines.push((renderer, !circle));
    let started = std::time::Instant::now();
    let mut chunk = vec![0.0f32; CHUNK * 4];
    let mut sent: u64 = 0;
    let mut event = Event([0; 128]);
    loop {
        while unsafe { (sdl.poll)(&mut event) } {
            match event.u32_at(0) {
                EVENT_QUIT | EVENT_MOUSE_BUTTON_DOWN => return,
                EVENT_KEY_DOWN if event.u32_at(28) == KEY_ESCAPE => return,
                EVENT_GAMEPAD_ADDED => {
                    unsafe { (sdl.open_gamepad)(event.u32_at(16)) };
                }
                EVENT_GAMEPAD_BUTTON_DOWN if matches!(event.0[20], BUTTON_EAST | BUTTON_START) => return,
                _ => {}
            }
        }
        let heard = match &output {
            Ok(output) => {
                while output.queued_bytes() < AHEAD_BYTES {
                    test.fill(&mut chunk);
                    output.put(&chunk);
                    sent += CHUNK as u64;
                }
                sent.saturating_sub((output.queued_bytes() / FRAME_BYTES) as u64)
            }
            Err(_) => (started.elapsed().as_secs_f64() * RATE as f64) as u64,
        };
        page(sdl, game, &lines, heard, circle, leave);
        unsafe { (sdl.present)(sdl.renderer) };
        unsafe { (sdl.delay)(FRAME_MILLISECONDS) };
    }
}

/// The `speakers:NAME` script step: the page with the first speaker lit, saved
/// as NAME.png, with a made-up device so that it shows without one.
pub(super) fn picture(game: &Game, name: &str) {
    let _ = THEME.set(Theme::parse(game.theme));
    let Some(sdl) = Sdl::open(game) else {
        println!("no window for the speaker test's picture");
        return;
    };
    let test = SpeakerTest::new();
    let lines = [
        ("Device: HDMI / DisplayPort 5.1 (pipewire)".to_string(), false),
        ("The system offers 6 channels at 48000 Hz.".to_string(), false),
        (renderer_line(&test), !test.has_circle()),
    ];
    TAKING_PICTURE.store(true, std::sync::atomic::Ordering::Relaxed);
    page(&sdl, game, &lines, 0, test.has_circle(), "back");
    save_picture(&sdl, name);
    TAKING_PICTURE.store(false, std::sync::atomic::Ordering::Relaxed);
    sdl.close();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_circling_noise_lights_the_speaker_it_is_nearest_to() {
        assert_eq!(nearest(-45.0), 0, "front left at the start");
        assert_eq!(nearest(45.0), 1);
        assert_eq!(nearest(135.0), 3);
        assert_eq!(nearest(225.0), 2);
    }
}
