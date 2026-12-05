//! The sound settings: the quality the port starts with, and restarts of the
//! sound for settings changed in the menu.
//!
//! The original's default rate is 22 kHz (`s_khz`, registered with the text
//! "22" in the sound's start, `fakk2.exe` 0x43e670). Earlier builds of the port
//! ignored the setting and played at 44.1 kHz, so their configs have 22 saved
//! although it was never heard. Here the default is 44, and a saved 22 is
//! changed to 44 once, which the config remembers as `s_khz_port`. What the
//! player picks after that stays.
//!
//! In the original, the menu's apply button didn't restart the sound for every
//! sound setting (the port's `docs/formats.md`, "Engine settings"): the
//! speaker setting waited for nothing, so nothing restarted; the 8-bit box
//! restarts the picture only; and so do sound settings applied together with
//! picture settings. Here the speaker setting waits for a restart of the sound
//! as the other sound settings do, and a restart of the picture restarts the
//! sound first when a sound setting waits.

use crate::code::*;
use crate::mods::cvar::{self, Cvar, ARCHIVE, SOUND_RESTART};
use recomp_runtime::Cpu;
use std::sync::atomic::{AtomicBool, Ordering};

/// Set once the saved quality has been looked at.
const DONE: &str = "s_khz_port";

/// Where the engine keeps the settings the sound reads when it starts:
/// `s_milesdriver`, `s_reverb`, `s_speaker_type`, `s_khz`, `s_loadas8bit`.
const SOUND_SETTINGS: [u32; 5] = [0x9b_403c, 0x9b_5d4c, 0x9b_5d84, 0xa6_0dc0, 0xa6_0df8];

/// Whether a saved rate is the one to raise.
fn raise(khz: i32, done: bool) -> bool {
    !done && khz == 22
}

/// What the sound's start needs set up before the engine asks for its settings.
fn prepare(cpu: &mut Cpu) {
    // Registered here before the engine does, so 44 is the default.
    let khz = Cvar::get(cpu, "s_khz", "44", ARCHIVE).integer(cpu);
    let done = Cvar::get(cpu, DONE, "0", ARCHIVE).integer(cpu) != 0;
    if raise(khz, done) {
        println!("sound quality: s_khz 22, saved by an earlier build, set to 44");
        Cvar::set(cpu, "s_khz", "44");
    }
    if !done {
        Cvar::set(cpu, DONE, "1");
    }
    // The engine registers it with the saved flag only, which it keeps beside
    // this one.
    Cvar::get(cpu, "s_speaker_type", "0", ARCHIVE | SOUND_RESTART);
}

/// The sound's start, cdecl.
pub fn f_0043e670(cpu: &mut Cpu) {
    let (eax, ecx, edx) = (cpu.eax, cpu.ecx, cpu.edx);
    prepare(cpu);
    (cpu.eax, cpu.ecx, cpu.edx) = (eax, ecx, edx);
    o_0043e670(cpu);
}

/// The `vid_restart` command: the picture's restart.
pub fn f_004212f0(cpu: &mut Cpu) {
    // Not again from within the sound's restart.
    static RESTARTING: AtomicBool = AtomicBool::new(false);
    let waiting = SOUND_SETTINGS.iter().any(|&at| Cvar::held_at(cpu, at).is_some_and(|setting| setting.waiting(cpu)));
    if waiting && !RESTARTING.swap(true, Ordering::Relaxed) {
        println!("sound settings wait for a restart: restarting the sound with the picture");
        let (eax, ecx, edx) = (cpu.eax, cpu.ecx, cpu.edx);
        // `S_Shutdown(0)` and `S_Init(0)`, which keep the sounds the game has
        // registered, as `snd_restart` (0x421350) does.
        cvar::call(cpu, f_0043e840, 0);
        cvar::call(cpu, f_0043e670, 0);
        (cpu.eax, cpu.ecx, cpu.edx) = (eax, ecx, edx);
        RESTARTING.store(false, Ordering::Relaxed);
    }
    o_004212f0(cpu);
}

#[cfg(test)]
mod tests {
    use super::raise;

    #[test]
    fn only_a_22_not_looked_at_yet_is_raised() {
        assert!(raise(22, false));
        assert!(!raise(22, true));
        assert!(!raise(11, false));
        assert!(!raise(44, false));
    }
}
