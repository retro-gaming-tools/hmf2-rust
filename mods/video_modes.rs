//! More sizes in the Video menu's resolution list.
//!
//! The menu's list is `ui/options.urc` in the player's `pak1.pk3`: a
//! drop-down whose entries are console commands ("set ui_newvidmode 9; set
//! r_mode 9") and a field whose `linkstring`s name the values of
//! `ui_newvidmode`, six 4:3 sizes up to 1600 x 1200. When the engine reads
//! that file (`FS_ReadFile`, 0x430df0), this adds wide sizes after the last
//! of each, and the desktop's size when it isn't among them. An entry sets
//! `r_mode -1` with `r_customwidth`/`r_customheight` (the engine saves them in
//! `fakk/config.cfg`, and the loader keeps a saved size instead of the screen's),
//! and restarts the video at once (`vid_restart`): Apply
//! restarts only when `r_mode`'s value changed, which it doesn't between two
//! custom sizes (zone `video-modes`, 2026-11-27). `ui_newvidmode` only names the field, so the added entries use
//! numbers from 20 up, which no `r_mode` has. The game's file isn't changed:
//! the text is added in memory, to whichever language's pack is loaded.
//!
//! Since this replaces `FS_ReadFile`, it also hands the engine `default.cfg`
//! with the controller's default binds after it (`gamepad::with_pad_binds`).

use crate::code::*;
use recomp_runtime::{host, Cpu};

/// The file the Video menu is in.
const MENU_FILE: &str = "ui/options.urc";
/// The binds the game starts from, and the Controls menu's *Default* runs.
const DEFAULTS_FILE: &str = "default.cfg";
/// The last original entries, after which the new ones go.
const LAST_NAME: &str = "linkstring 9 \"1600 x 1200\"";
const LAST_ENTRY: &str = "addpopup \"MENU\" \"1600 x 1200\"";
/// The added sizes, besides the desktop's.
/// 16:9, the 16:10 ones of the Steam Deck (1280 x 800) and of laptops and office
/// screens, and the 21:9 ones (2560 x 1080, 3440 x 1440, 3840 x 1600, 5120 x 2160).
const WIDE: [(u32, u32); 17] = [
    (1280, 720), (1280, 800), (1440, 900), (1600, 900), (1680, 1050), (1920, 1080), (1920, 1200),
    (2560, 1080), (2560, 1440), (2560, 1600), (2880, 1800), (3440, 1440), (3840, 1600), (3840, 2160),
    (3840, 2400), (5120, 2160), (1920, 800),
];
/// The sizes the original list has.
const LISTED: [(u32, u32); 6] = [(640, 480), (800, 600), (1024, 768), (1152, 864), (1280, 1024), (1600, 1200)];
/// The first `ui_newvidmode` number of an added entry.
const FIRST_NUMBER: usize = 20;
/// `Z_TagMalloc(size)` and `Z_Free(pointer)` as FS_ReadFile and FS_FreeFile use them (cdecl).
const ALLOCATE: fn(&mut Cpu) = f_004392a0;
const FREE: fn(&mut Cpu) = f_004392b0;
/// Any address in `fakk2.exe`'s code, for the return the called function pops.
const RETURN: u32 = 0x430df0;

/// The sizes to add: the wide ones and the desktop's, without the listed ones.
fn added_sizes(desktop: Option<(u32, u32)>) -> Vec<(u32, u32)> {
    let mut sizes: Vec<_> = WIDE.to_vec();
    if let Some(size) = desktop.filter(|&(w, h)| w >= 640 && h >= 480) {
        sizes.push(size);
    }
    sizes.retain(|size| !LISTED.contains(size));
    sizes.sort_by_key(|&(w, h)| (w, h));
    sizes.dedup();
    sizes
}

/// The menu text with the sizes added, or None when it isn't the expected file.
fn with_sizes(text: &str, sizes: &[(u32, u32)]) -> Option<String> {
    let mut names = String::new();
    let mut entries = String::new();
    for (n, (w, h)) in sizes.iter().enumerate() {
        let number = FIRST_NUMBER + n;
        names.push_str(&format!("\r\nlinkstring {number} \"{w} x {h}\""));
        entries.push_str(&format!(
            "\r\naddpopup \"MENU\" \"{w} x {h}\" command \"set ui_newvidmode {number}; set r_customwidth {w}; set r_customheight {h}; set r_mode -1; vid_restart\""
        ));
    }
    // Where the marker's line ends, before its "\r\n".
    let line_end = |marker: &str| {
        let at = text.find(marker)?;
        let end = text[at..].find('\n').map_or(text.len(), |n| at + n);
        Some(if text[..end].ends_with('\r') { end - 1 } else { end })
    };
    let (a, b) = (line_end(LAST_NAME)?, line_end(LAST_ENTRY)?);
    if b < a {
        return None;
    }
    Some(format!("{}{names}{}{entries}{}", &text[..a], &text[a..b], &text[b..]))
}

/// Calls a cdecl guest function with arguments, and returns eax.
fn call(cpu: &mut Cpu, function: fn(&mut Cpu), arguments: &[u32]) -> u32 {
    let saved = cpu.esp;
    for &argument in arguments.iter().rev() {
        cpu.push(argument);
    }
    cpu.push(RETURN);
    function(cpu);
    cpu.esp = saved;
    cpu.eax
}

pub fn f_00430df0(cpu: &mut Cpu) {
    let name_at = cpu.r32(cpu.esp + 4);
    let buffer_at = cpu.r32(cpu.esp + 8);
    o_00430df0(cpu);
    if name_at == 0 || buffer_at == 0 || cpu.eax as i32 <= 0 {
        return;
    }
    let name = cpu.string(name_at).replace('\\', "/");
    let menu = name.eq_ignore_ascii_case(MENU_FILE);
    if !menu && !name.eq_ignore_ascii_case(DEFAULTS_FILE) {
        return;
    }
    let length = cpu.eax;
    let old = cpu.r32(buffer_at);
    let bytes: Vec<u8> = (0..length).map(|n| cpu.r8(old + n)).collect();
    let text = if menu {
        let desktop = host::video::desktop_size().map(|(w, h)| (w as u32, h as u32));
        let Some(text) = with_sizes(&String::from_utf8_lossy(&bytes), &added_sizes(desktop)) else {
            return;
        };
        text.into_bytes()
    } else {
        host::gamepad::with_pad_binds(&bytes)
    };
    let new = call(cpu, ALLOCATE, &[text.len() as u32 + 1]);
    if new == 0 {
        cpu.eax = length;
        return;
    }
    for (n, byte) in text.iter().copied().chain(std::iter::once(0)).enumerate() {
        cpu.w8(new + n as u32, byte);
    }
    call(cpu, FREE, &[old]);
    cpu.w32(buffer_at, new);
    cpu.eax = text.len() as u32;
}

#[cfg(test)]
mod tests {
    use super::{added_sizes, with_sizes};

    const MENU: &str = "linkcvar \"ui_newvidmode\"\r\nlinkstring 8 \"1280 x 1024\"\r\nlinkstring 9 \"1600 x 1200\"\r\n\r\n}\r\naddpopup \"MENU\" \"1600 x 1200\" command \"set ui_newvidmode 9; set r_mode 9\"\r\n//addpopup x\r\n}\r\n";

    #[test]
    fn sizes_go_after_the_last_original_entries() {
        let text = with_sizes(MENU, &[(1920, 1080)]).unwrap();
        assert!(text.contains("linkstring 9 \"1600 x 1200\"\r\nlinkstring 20 \"1920 x 1080\"\r\n\r\n}"));
        assert!(text.contains("set r_mode 9\"\r\naddpopup \"MENU\" \"1920 x 1080\" command \"set ui_newvidmode 20; set r_customwidth 1920; set r_customheight 1080; set r_mode -1; vid_restart\"\r\n//addpopup"));
    }

    #[test]
    fn the_16_10_sizes_are_added() {
        let sizes = added_sizes(None);
        for size in [(1280, 800), (1440, 900), (1680, 1050), (1920, 1200), (2560, 1600), (2880, 1800), (3840, 2400)] {
            assert!(sizes.contains(&size), "{size:?} is missing");
        }
    }

    #[test]
    fn the_21_9_sizes_are_added() {
        let sizes = added_sizes(None);
        for size in [(2560, 1080), (3440, 1440), (3840, 1600), (5120, 2160)] {
            assert!(sizes.contains(&size), "{size:?} is missing");
        }
    }

    #[test]
    fn another_file_is_left_alone() {
        assert!(with_sizes("menu \"main\"", &[(1920, 1080)]).is_none());
    }

    #[test]
    fn the_desktop_size_is_added_once() {
        assert!(added_sizes(Some((1920, 1080))).iter().filter(|&&s| s == (1920, 1080)).count() == 1);
        assert!(added_sizes(Some((3440, 1440))).contains(&(3440, 1440)));
        assert!(!added_sizes(Some((1600, 1200))).contains(&(1600, 1200)));
    }
}
