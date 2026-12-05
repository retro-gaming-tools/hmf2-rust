//! The engine's settings (cvars, `fakk2.exe`; the port's `docs/formats.md`),
//! for the mods that read and set them.

use crate::code::*;
use recomp_runtime::Cpu;

/// Any address in `fakk2.exe`'s code, for the return the called function pops.
const RETURN: u32 = 0x42ee00;
/// The value waiting for a restart, 0 if none.
const WAITING: u32 = 0x0c;
/// The setting's value as a whole number.
const INTEGER: u32 = 0x20;
/// The flag of a setting saved in the game's config (`CVAR_ARCHIVE`).
pub const ARCHIVE: u32 = 1;
/// The flag of a setting that waits for a restart of the sound: the menu's
/// apply button then runs `snd_restart`.
pub const SOUND_RESTART: u32 = 0x1000;
/// Room for each text written below the stack, with its ending 0.
const TEXT: u32 = 64;

/// A setting the engine holds.
pub struct Cvar(u32);

impl Cvar {
    /// `Cvar_Get(name, value, flags)` (0x42ee00, cdecl): the setting, made
    /// with `value` when there's none, which is then its default too.
    pub fn get(cpu: &mut Cpu, name: &str, value: &str, flags: u32) -> Cvar {
        let saved = cpu.esp;
        let (name, value) = texts(cpu, name, value);
        cpu.push(flags);
        cpu.push(value);
        cpu.push(name);
        cpu.push(RETURN);
        f_0042ee00(cpu);
        cpu.esp = saved;
        Cvar(cpu.eax)
    }

    /// `Cvar_Set(name, value)` (0x42f2a0, cdecl), which changes a setting that
    /// otherwise waits for a restart at once.
    pub fn set(cpu: &mut Cpu, name: &str, value: &str) {
        let saved = cpu.esp;
        let (name, value) = texts(cpu, name, value);
        cpu.push(value);
        cpu.push(name);
        cpu.push(RETURN);
        f_0042f2a0(cpu);
        cpu.esp = saved;
    }

    /// The setting whose address the engine keeps at `at`, once it has asked
    /// for it.
    pub fn held_at(cpu: &Cpu, at: u32) -> Option<Cvar> {
        Some(cpu.r32(at)).filter(|&setting| setting != 0).map(Cvar)
    }

    /// Whether a changed value waits for a restart.
    pub fn waiting(&self, cpu: &Cpu) -> bool {
        cpu.r32(self.0 + WAITING) != 0
    }

    pub fn integer(&self, cpu: &Cpu) -> i32 {
        cpu.r32(self.0 + INTEGER) as i32
    }
}

/// Calls a cdecl function of `fakk2.exe` that takes one number.
pub fn call(cpu: &mut Cpu, function: fn(&mut Cpu), argument: u32) {
    let saved = cpu.esp;
    cpu.push(argument);
    cpu.push(RETURN);
    function(cpu);
    cpu.esp = saved;
}

/// Writes two texts below the stack, moves the stack below them, and gives
/// their addresses. The engine copies what it keeps.
fn texts(cpu: &mut Cpu, first: &str, second: &str) -> (u32, u32) {
    let at = (cpu.esp - 2 * TEXT) & !3;
    for (start, text) in [(at, first), (at + TEXT, second)] {
        for (n, byte) in text.bytes().take(TEXT as usize - 1).chain(std::iter::once(0)).enumerate() {
            cpu.w8(start + n as u32, byte);
        }
    }
    cpu.esp = at;
    (at, at + TEXT)
}
