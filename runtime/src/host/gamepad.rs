//! A controller, for FAKK 2. The engine has its own joystick support through
//! winmm (`joyGetPosEx`, cvar `in_joystick`): the first two axes become the
//! arrow keys, which the default binds use for walking, and button N becomes
//! the key JOYN, bound in `CONFIG` (the runtime hands the game that file as
//! `fakk/fakk2-rust-pad.cfg`, which the command line `exec`s). Looking around
//! goes through the mouse: the right stick moves the pointer the engine puts
//! back in the middle each frame, so it turns as the mouse does, with the
//! mouse's sensitivity.
//!
//! While a menu is up (`opengl::menu_shown`), the joystick reads as centred
//! and both sticks move the menu's pointer: South clicks, East goes back.
//! Start is Escape everywhere: the menu in play, back in a menu.

use crate::cpu::Cpu;
use crate::host::{opengl, video};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Instant;

const WM_KEYDOWN: u32 = 0x100;
const WM_KEYUP: u32 = 0x101;
const WM_MOUSEMOVE: u32 = 0x200;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONUP: u32 = 0x202;
const VK_ESCAPE: u32 = 0x1b;
/// Escape's lParam: scan code 1, as the engine reads keys.
const ESCAPE_SCANCODE: u32 = 41;

pub const AXIS_LEFT_TRIGGER: u8 = 4;
pub const AXIS_RIGHT_TRIGGER: u8 = 5;
const TRIGGER_PRESS: f32 = 0.5;
const TRIGGER_RELEASE: f32 = 0.3;
pub const BUTTON_SOUTH: u8 = 0;
pub const BUTTON_EAST: u8 = 1;
pub const BUTTON_START: u8 = 6;
const BUTTON_DPAD_UP: u8 = 11;
const BUTTON_DPAD_DOWN: u8 = 12;
const BUTTON_DPAD_LEFT: u8 = 13;
const BUTTON_DPAD_RIGHT: u8 = 14;
/// The joystick buttons the triggers are: JOY12 and JOY13.
const TRIGGER_BUTTONS: [u32; 2] = [11, 12];
/// JOY14, no real button, bound to `+speed`: held on a light push of the left
/// stick while "Always run" is on, so that a light push walks and a full push
/// runs. With it off, Julie walks at any tilt, as in the original.
const WALK_BUTTON: u32 = 13;
/// Buttons the joystick reports: SDL's 0 to 10 as they are (JOY1 to JOY11),
/// then the triggers and the walk button.
const JOYSTICK_BUTTONS: u32 = 14;
/// The left stick's tilt up to which Julie walks; past it she runs. The engine
/// takes the stick as arrow keys (on or off), so this is the only gentler step
/// it has (user, 2026-11-29: as Drakan's left stick, for jump-and-run parts).
/// 0.85 (user, 2026-11-29: at 0.7 she ran too soon).
const WALK_TILT: f32 = 0.85;

/// The engine's `cl_run` cvar: a pointer to its `cvar_t` (set in `CL_Init`,
/// `fakk2.exe` 0x42ee00 `Cvar_Get("cl_run", "1")`), and the integer value's
/// offset in it, the menu's "Always run" checkbox (`ui/controls.urc`). The
/// usercmd's run bit 8 is set when `+speed` is held XOR `cl_run` is on
/// (0x423474), as in Quake 3: measured with `viewpos` (zone `stick-measure`),
/// `cl_run` 1 with `+speed` held walks about 90 units a second.
mod cl_run {
    pub const CVAR_POINTER: u32 = 0xc9_f298;
    pub const INTEGER: u32 = 0x20;
}

/// Whether the game runs with nothing held: "Always run" (`cl_run`) on.
fn runs_by_default(cpu: &Cpu) -> bool {
    let cvar = cpu.r32(cl_run::CVAR_POINTER);
    cvar != 0 && cpu.r32(cvar + cl_run::INTEGER) != 0
}

/// The binds for the joystick's keys. JOYN is SDL button N-1; the d-pad is
/// the hat, JOY24 to JOY27 (up, down, right, left).
// No `;` in it: the engine splits commands there, comments too.
const CONFIG: &str = "// Written by the port for the controller. Changed binds are kept in the game's own settings.
bind JOY1 \"+moveup\"
bind JOY2 \"+movedown\"
bind JOY3 \"+use\"
bind JOY4 \"+cameralook\"
bind JOY5 \"inventory\"
bind JOY8 \"+speed\"
bind JOY9 \"centerview\"
bind JOY10 \"previnv\"
bind JOY11 \"nextinv\"
bind JOY12 \"+attackleft\"
bind JOY13 \"+attackright\"
bind JOY14 \"+speed\"
bind JOY24 \"warpinv swords\"
bind JOY25 \"warpinv health\"
bind JOY26 \"warpinv guns\"
bind JOY27 \"warpinv defense\"
";
/// The file as the game opens it.
const CONFIG_FILE: &str = "fakk/fakk2-rust-pad.cfg";
static CONFIG_PATH: OnceLock<Option<PathBuf>> = OnceLock::new();

/// Worn sticks don't quite centre, so small readings count as none.
const DEAD_ZONE: f32 = 0.18;
/// Pointer pixels a second at full tilt: the left and right stick in a menu,
/// and the right stick turning in play (x, y).
const MENU_SPEEDS: [f32; 2] = [420.0, 420.0];
const LOOK_SPEED: [f32; 2] = [1400.0, 800.0];
/// Longer gaps are a stall, which shouldn't throw the pointer or the view.
const LONGEST_STEP: f32 = 0.1;
/// The game's window, as `GetWindowRect` gives it: the pointer stays in it.
const SCREEN_RIGHT: i32 = 639;
const SCREEN_BOTTOM: i32 = 479;

pub struct Pad {
    /// Each stick's x and y, from -1 to 1.
    pub sticks: [[f32; 2]; 2],
    /// Whether the left and right triggers are pressed.
    triggers: [bool; 2],
    /// SDL buttons held, by number.
    buttons: u32,
    last: Instant,
    /// Fractions of a pixel carried over, so slow movement still moves.
    leftover: [f32; 2],
    /// Whether South holds the menu's mouse button.
    pub clicking: bool,
}

impl Default for Pad {
    fn default() -> Pad {
        Pad { sticks: [[0.0; 2]; 2], triggers: [false; 2], buttons: 0, last: Instant::now(), leftover: [0.0; 2], clicking: false }
    }
}

/// Past the dead zone, a squared curve gives fine control near the centre.
fn curve(value: f32) -> f32 {
    let beyond = ((value.abs() - DEAD_ZONE) / (1.0 - DEAD_ZONE)).clamp(0.0, 1.0);
    value.signum() * beyond * beyond
}

/// A stick as winmm gives an axis: 0 to 65535, 32768 in the middle (and
/// within the dead zone, so the engine's own threshold sees no walking).
fn axis_position(value: f32) -> u32 {
    if value.abs() < DEAD_ZONE {
        return 0x8000;
    }
    (0x8000 as f32 + value.clamp(-1.0, 1.0) * 32767.0).round() as u32
}

/// The joystick's state for `joyGetPosEx`: x, y, z, r, u, v, buttons and the
/// hat's angle in hundredths of a degree (0xffff when centred). Centred, with
/// nothing pressed, while a menu is up. `runs` is whether "Always run" is on:
/// then a light push holds the walk button.
pub fn joystick(pad: &Pad, menu: bool, runs: bool) -> ([u32; 6], u32, u32) {
    if menu {
        return ([0x8000; 6], 0, 0xffff);
    }
    let mut axes = [0x8000; 6];
    axes[0] = axis_position(pad.sticks[0][0]);
    axes[1] = axis_position(pad.sticks[0][1]);
    let mut buttons = pad.buttons & 0x7ff & !(1 << BUTTON_START);
    let tilt = pad.sticks[0][0].abs().max(pad.sticks[0][1].abs());
    if runs && tilt >= DEAD_ZONE && tilt < WALK_TILT {
        buttons |= 1 << WALK_BUTTON;
    }
    for (index, &button) in TRIGGER_BUTTONS.iter().enumerate() {
        if pad.triggers[index] {
            buttons |= 1 << button;
        }
    }
    let held = |button: u8| pad.buttons & (1 << button) != 0;
    let hat = if held(BUTTON_DPAD_UP) {
        0
    } else if held(BUTTON_DPAD_DOWN) {
        18000
    } else if held(BUTTON_DPAD_RIGHT) {
        9000
    } else if held(BUTTON_DPAD_LEFT) {
        27000
    } else {
        0xffff
    };
    (axes, buttons, hat)
}

/// Records an axis, numbered as SDL does: left x and y, right x and y, then the
/// left and right triggers.
pub fn set_axis(cpu: &mut Cpu, axis: u8, value: f32) {
    match axis {
        0..=3 => cpu.host.pad.sticks[(axis / 2) as usize][(axis % 2) as usize] = value,
        AXIS_LEFT_TRIGGER | AXIS_RIGHT_TRIGGER => {
            let index = (axis - AXIS_LEFT_TRIGGER) as usize;
            let held = cpu.host.pad.triggers[index];
            // Two thresholds, so a finger resting near one doesn't flicker.
            cpu.host.pad.triggers[index] = value >= if held { TRIGGER_RELEASE } else { TRIGGER_PRESS };
        }
        _ => {}
    }
}

/// The controller was unplugged: nothing stays held.
pub fn removed(cpu: &mut Cpu) {
    let clicking = cpu.host.pad.clicking;
    cpu.host.pad = Pad::default();
    if clicking {
        let held = video::held_keys(cpu);
        let (x, y) = cpu.host.pointer;
        cpu.host.post((WM_LBUTTONUP, held, x | (y << 16)));
    }
}

/// Moves the pointer for the time since the last call: the menu's pointer, or
/// the view in play.
pub fn advance(cpu: &mut Cpu) {
    let menu = opengl::menu_shown();
    let pad = &mut cpu.host.pad;
    let now = Instant::now();
    let elapsed = (now - pad.last).as_secs_f32().min(LONGEST_STEP);
    pad.last = now;
    let mut whole = [0i32; 2];
    for axis in 0..2 {
        let wanted: f32 = if menu {
            (0..2).map(|stick| curve(pad.sticks[stick][axis]) * MENU_SPEEDS[stick] * elapsed).sum()
        } else {
            curve(pad.sticks[1][axis]) * LOOK_SPEED[axis] * elapsed
        };
        let total = pad.leftover[axis] + wanted;
        whole[axis] = total.trunc() as i32;
        pad.leftover[axis] = total.fract();
    }
    if whole == [0, 0] {
        return;
    }
    let held = video::held_keys(cpu);
    let (x, y) = cpu.host.pointer;
    let x = (x as i32 + whole[0]).clamp(0, SCREEN_RIGHT) as u32;
    let y = (y as i32 + whole[1]).clamp(0, SCREEN_BOTTOM) as u32;
    cpu.host.pointer = (x, y);
    cpu.host.post((WM_MOUSEMOVE, held, x | (y << 16)));
}

/// Handles a controller button going down or up.
pub fn set_button(cpu: &mut Cpu, button: u8, down: bool) {
    if button >= 32 {
        return;
    }
    let pad = &mut cpu.host.pad;
    pad.buttons = if down { pad.buttons | 1 << button } else { pad.buttons & !(1 << button) };
    let menu = opengl::menu_shown();
    let escape = button == BUTTON_START || (menu && button == BUTTON_EAST);
    if escape {
        let lparam = video::key_lparam(ESCAPE_SCANCODE).unwrap_or(0) | 1 | if down { 0 } else { 0xc000_0000 };
        cpu.host.post((if down { WM_KEYDOWN } else { WM_KEYUP }, VK_ESCAPE, lparam));
        return;
    }
    // South clicks in a menu; its release always ends a click it began, even
    // if the menu closed meanwhile.
    if button == BUTTON_SOUTH && (menu && down || cpu.host.pad.clicking && !down) {
        cpu.host.pad.clicking = down;
        let held = video::held_keys(cpu);
        let (x, y) = cpu.host.pointer;
        let message = if down { WM_LBUTTONDOWN } else { WM_LBUTTONUP };
        cpu.host.post((message, held, x | (y << 16)));
    }
}

/// `joyGetDevCapsA`'s answer: 6 axes, the buttons and a hat, written into the
/// game's JOYCAPSA.
pub fn write_caps(cpu: &mut Cpu, at: u32) {
    const JOYCAPS_HASPOV: u32 = 0x10;
    const JOYCAPS_POV4DIR: u32 = 0x20;
    const JOYCAPS_HASZ: u32 = 1;
    const JOYCAPS_HASR: u32 = 2;
    const JOYCAPS_HASU: u32 = 4;
    const JOYCAPS_HASV: u32 = 8;
    for offset in (0..0x194).step_by(4) {
        cpu.w32(at + offset, 0);
    }
    for (index, byte) in b"Controller".iter().enumerate() {
        cpu.w8(at + 4 + index as u32, *byte);
    }
    // The maximum of x, y, z, then r, u, v (the minimums stay 0).
    for offset in [0x28, 0x30, 0x38, 0x4c, 0x54, 0x5c] {
        cpu.w32(at + offset, 0xffff);
    }
    cpu.w32(at + 0x3c, JOYSTICK_BUTTONS); // wNumButtons
    cpu.w32(at + 0x40, 10); // wPeriodMin
    cpu.w32(at + 0x44, 1000); // wPeriodMax
    cpu.w32(at + 0x60, JOYCAPS_HASZ | JOYCAPS_HASR | JOYCAPS_HASU | JOYCAPS_HASV | JOYCAPS_HASPOV | JOYCAPS_POV4DIR);
    cpu.w32(at + 0x64, 6); // wMaxAxes
    cpu.w32(at + 0x68, 6); // wNumAxes
    cpu.w32(at + 0x6c, 32); // wMaxButtons
}

/// `joyGetPosEx`: fills the game's JOYINFOEX (x at +8 to the hat at +40).
pub fn write_position(cpu: &mut Cpu, at: u32) {
    let (axes, mut buttons, hat) = joystick(&cpu.host.pad, opengl::menu_shown(), runs_by_default(cpu));
    // The launcher's Left stick row (`mods/left_stick.rs`): *Original* (1)
    // never holds the walk button.
    if super::mod_choice(cpu, "left_stick") == Some(1) {
        buttons &= !(1 << WALK_BUTTON);
    }
    for (index, value) in axes.iter().enumerate() {
        cpu.w32(at + 8 + 4 * index as u32, *value);
    }
    cpu.w32(at + 32, buttons);
    cpu.w32(at + 36, buttons.count_ones());
    cpu.w32(at + 40, hat);
}

/// The controller's binds, for a game path relative to its folder: written
/// once into the port's files folder and handed to the game for its `exec`.
pub fn config_file(relative: &str) -> Option<&'static Path> {
    let relative = relative.replace('\\', "/");
    if !relative.trim_start_matches("./").eq_ignore_ascii_case(CONFIG_FILE) {
        return None;
    }
    CONFIG_PATH
        .get_or_init(|| {
            let folder = crate::host::launcher::files_folder().unwrap_or_else(|| PathBuf::from("."));
            let path = folder.join("fakk2-rust-pad.cfg");
            std::fs::create_dir_all(&folder).ok()?;
            std::fs::write(&path, CONFIG).ok()?;
            Some(path)
        })
        .as_deref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resting_stick_is_centred() {
        assert_eq!(axis_position(0.1), 0x8000);
        assert_eq!(axis_position(-0.17), 0x8000);
        assert_eq!(axis_position(1.0), 0xffff);
        assert_eq!(axis_position(-1.0), 1);
    }

    #[test]
    fn the_joystick_is_idle_in_menus() {
        let mut pad = Pad::default();
        pad.sticks[0] = [1.0, 0.0];
        pad.buttons = 1;
        pad.triggers[1] = true;
        assert_eq!(joystick(&pad, true, true), ([0x8000; 6], 0, 0xffff));
        let (axes, buttons, hat) = joystick(&pad, false, true);
        assert_eq!(axes[0], 0xffff);
        assert_eq!(buttons, 1 | 1 << 12);
        assert_eq!(hat, 0xffff);
    }

    #[test]
    fn start_and_the_d_pad_are_not_joystick_buttons() {
        let mut pad = Pad::default();
        pad.buttons = 1 << BUTTON_START | 1 << BUTTON_DPAD_RIGHT;
        let (_, buttons, hat) = joystick(&pad, false, true);
        assert_eq!(buttons, 0);
        assert_eq!(hat, 9000);
    }

    #[test]
    fn a_light_push_walks_when_the_game_runs() {
        let mut pad = Pad::default();
        pad.sticks[0] = [0.0, -0.5];
        assert_eq!(joystick(&pad, false, true).1, 1 << WALK_BUTTON);
        // Always run off: the game walks by itself, at any tilt.
        assert_eq!(joystick(&pad, false, false).1, 0);
        pad.sticks[0] = [0.0, -0.9];
        assert_eq!(joystick(&pad, false, false).1, 0);
        // A full push runs, a resting stick holds nothing.
        assert_eq!(joystick(&pad, false, true).1, 0);
        pad.sticks[0] = [0.1, 0.0];
        assert_eq!(joystick(&pad, false, true).1, 0);
    }

    #[test]
    fn every_bound_key_is_a_button_or_the_hat() {
        for line in CONFIG.lines().filter(|line| line.starts_with("bind JOY")) {
            let number: u32 = line[8..].split(' ').next().unwrap().parse().unwrap();
            assert!(number <= JOYSTICK_BUTTONS || (24..=27).contains(&number), "{line}");
        }
    }
}
