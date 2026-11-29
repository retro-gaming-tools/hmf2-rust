//! The Video menu's resolution field at the port's own size.
//!
//! The port starts the game at the display's size (`r_mode -1` with
//! `r_customwidth`/`r_customheight`). The menu's resolution field shows the
//! cvar `ui_newvidmode`, which `fakk2.exe` 0x40ab60 sets to the number in
//! `r_mode` when the menu opens, and the field turns that into text through
//! its drop-down's entries (`ui/options.urc`: modes 3 to 9, "640 x 480" to
//! "1600 x 1200"). -1 has no entry, so the field read "-1" (user,
//! 2026-11-25). When the frame isn't one of those sizes, this sets the cvar to
//! the size as text, "1920 x 1080", which the field shows as it is. Picking a
//! size from the list still sets `r_mode` as in the original.

use crate::code::*;
use recomp_runtime::Cpu;

/// The frame's width and height (glconfig).
const VIDEO_WIDTH: u32 = 0xb12868;
const VIDEO_HEIGHT: u32 = 0xb1286c;
/// The string "ui_newvidmode" in `fakk2.exe`.
const UI_NEWVIDMODE: u32 = 0x4df828;
/// The sizes the menu's list names.
const LISTED: [(u32, u32); 6] = [(640, 480), (800, 600), (1024, 768), (1152, 864), (1280, 1024), (1600, 1200)];
/// Any address in `fakk2.exe`'s code, for the return the called function pops.
const RETURN: u32 = 0x40ab60;

/// The field's text for a frame size, when the menu's list has no entry for it.
fn label(width: u32, height: u32) -> Option<String> {
    (!LISTED.contains(&(width, height))).then(|| format!("{width} x {height}"))
}

/// `Cvar_Set(name, value)` (0x42f2a0, cdecl) with a value written below the
/// stack.
fn set_cvar(cpu: &mut Cpu, name: u32, value: &str) {
    let saved = cpu.esp;
    let text = (saved - 64) & !3;
    for (n, byte) in value.bytes().chain(std::iter::once(0)).take(63).enumerate() {
        cpu.w8(text + n as u32, byte);
    }
    cpu.esp = text;
    cpu.push(text);
    cpu.push(name);
    cpu.push(RETURN);
    f_0042f2a0(cpu);
    cpu.esp = saved;
}

pub fn f_0040ab60(cpu: &mut Cpu) {
    o_0040ab60(cpu);
    if let Some(text) = label(cpu.r32(VIDEO_WIDTH), cpu.r32(VIDEO_HEIGHT)) {
        set_cvar(cpu, UI_NEWVIDMODE, &text);
    }
}

#[cfg(test)]
mod tests {
    use super::label;

    #[test]
    fn only_sizes_the_list_lacks_get_a_label() {
        assert_eq!(label(1920, 1080).as_deref(), Some("1920 x 1080"));
        assert_eq!(label(1024, 768), None);
    }
}
