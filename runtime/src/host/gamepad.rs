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
//!
//! While a row of the game's Controls menu waits for a key (`BIND_WAITING`),
//! every other button reports as itself, A and B included, so each can be
//! bound there; Start cancels. Buttons already held when the wait began, such
//! as the A that clicked the row, count only after a release.
//!
//! The left stick's directions can be bound too: pushed while a row waits, it
//! reports that one axis, which the engine takes as an arrow key. A stick held
//! since before the wait counts once it has been back at the centre. The right
//! stick is the mouse and can't be bound.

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
/// The engine's pointer to the Controls menu's key label that waits for a key,
/// zero when none does (set at 0x4bc120, cleared by the key at 0x4bc250).
const BIND_WAITING: u32 = 0x9b_1000;
/// SDL's buttons past the d-pad: share, the four paddles and the touchpad. They
/// are JOY15 to JOY20.
const EXTRA_BUTTONS: std::ops::RangeInclusive<u8> = 15..=20;
/// JOY14, no real button, bound to `+speed`: held on a light push of the left
/// stick while "Always run" is on, so that a light push walks and a full push
/// runs. With it off, Julie walks at any tilt, as in the original.
const WALK_BUTTON: u32 = 13;
/// Buttons the joystick reports: SDL's 0 to 10 as they are (JOY1 to JOY11),
/// then the triggers, the walk button and the extra buttons.
const JOYSTICK_BUTTONS: u32 = 20;
/// The left stick's tilt, its distance from the centre in any direction, up to
/// which Julie walks; past it she runs. The engine takes the stick as arrow keys
/// (on or off), so this is the only gentler step it has (user, 2026-11-29: as
/// Drakan's left stick, for jump-and-run parts). 0.85 (user, 2026-11-29: at 0.7
/// she ran too soon).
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

/// The engine's `+movedown` button (crouch), a Quake 3 `kbutton_t` at 0xc9f2a0
/// (its handler is 0x41dc10), and its `active` field: set while any key or
/// button bound to it is held.
mod in_down {
    pub const ACTIVE: u32 = 0xc9_f2b0;
}

/// Whether crouch is held, on the controller or the keyboard.
fn crouch_held(cpu: &Cpu) -> bool {
    cpu.r32(in_down::ACTIVE) != 0
}

/// While crouched, how far from straight sideways the stick still rolls. The
/// rest of the circle crawls forward or back.
const ROLL_SECTOR: f32 = std::f32::consts::PI / 6.0;

/// The binds for the joystick's keys. JOYN is SDL button N-1; the d-pad is
/// the hat, JOY24 to JOY27 (up, down, right, left).
// No `;` in it: the engine splits commands there, comments too.
const CONFIG: &str = "// The port's default controller binds.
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
/// What the file holds once the game's settings have controller binds: only the
/// walk button's, which is no button the player could bind again.
const CONFIG_KEPT: &str = "// Written by the port: your controller binds are in the game's settings.
bind JOY14 \"+speed\"
";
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
    /// While a Controls row waits for a key: the joystick buttons and d-pad
    /// directions held since before the wait, not reported until released.
    held_back: Option<HeldBack>,
}

/// What was already held when a wait began, and is still held.
#[derive(Clone, Copy)]
struct HeldBack {
    buttons: u32,
    hat: bool,
    stick: bool,
}

/// How far the left stick is pushed to count as a direction for a waiting row,
/// and how close to the centre it must have been if it was pushed before.
const BIND_TILT: f32 = 0.6;
const BIND_REST: f32 = 0.3;

impl Default for Pad {
    fn default() -> Pad {
        Pad { sticks: [[0.0; 2]; 2], triggers: [false; 2], buttons: 0, last: Instant::now(), leftover: [0.0; 2], clicking: false, held_back: None }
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

/// How far the stick is from the centre. Not `f32::hypot`: that calls the C
/// library's `hypotf`, which a program built against a newer glibc asks for in
/// its 2.35 version, and the Linux program is to need 2.34 only.
fn distance(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

/// The stick as one of eight directions of equal size, each axis fully pushed or
/// centred. The engine takes each axis as an arrow key of its own, so given the
/// stick as it is, anything past the dead zone beside straight ahead (about 11
/// degrees at a full push) already moves diagonally; here it takes 22.5.
fn eight_ways(x: f32, y: f32) -> [f32; 2] {
    let tilt = distance(x, y);
    if tilt < DEAD_ZONE {
        return [0.0, 0.0];
    }
    let least = tilt * (std::f32::consts::PI / 8.0).sin();
    [x, y].map(|value| if value.abs() > least { value.signum() } else { 0.0 })
}

/// The stick while crouched, as one of four directions. The game then only
/// crawls forward or back and rolls left or right, and sideways wins over the
/// other (`global/julie_torso.st`, `CROUCH_IDLE` to `CROUCH_WALK_BACKWARD`), so a
/// diagonal is a sideways roll. Only a stick within `ROLL_SECTOR` of straight
/// sideways rolls (user, 2026-12-04: a push a little to the side rolled).
fn crouched_ways(x: f32, y: f32) -> [f32; 2] {
    let tilt = distance(x, y);
    if tilt < DEAD_ZONE {
        [0.0, 0.0]
    } else if y.abs() < tilt * ROLL_SECTOR.sin() {
        [x.signum(), 0.0]
    } else {
        [0.0, y.signum()]
    }
}

/// The joystick's state for `joyGetPosEx`: x, y, z, r, u, v, buttons and the
/// hat's angle in hundredths of a degree (0xffff when centred). Centred, with
/// nothing pressed, while a menu is up. `runs` is whether "Always run" is on,
/// `crouched` whether crouch is held. `light_walks` is the launcher's *Left
/// stick* row on *Light push walks*: the stick then gives eight equal
/// directions, four while crouched, and a light push holds the walk button
/// while the game runs. Otherwise (*Original*) each axis goes through.
pub fn joystick(pad: &Pad, menu: bool, runs: bool, crouched: bool, light_walks: bool) -> ([u32; 6], u32, u32) {
    if menu {
        return ([0x8000; 6], 0, 0xffff);
    }
    let [x, y] = pad.sticks[0];
    let [across, along] = match (light_walks, crouched) {
        (true, true) => crouched_ways(x, y),
        (true, false) => eight_ways(x, y),
        (false, _) => [x, y],
    };
    let mut axes = [0x8000; 6];
    axes[0] = axis_position(across);
    axes[1] = axis_position(along);
    let mut buttons = real_buttons(pad);
    let tilt = distance(x, y);
    if light_walks && runs && tilt >= DEAD_ZONE && tilt < WALK_TILT {
        buttons |= 1 << WALK_BUTTON;
    }
    (axes, buttons, hat(pad))
}

/// The joystick's buttons for the buttons and triggers held, Start left out.
fn real_buttons(pad: &Pad) -> u32 {
    let mut buttons = pad.buttons & 0x7ff & !(1 << BUTTON_START);
    for (index, button) in EXTRA_BUTTONS.enumerate() {
        if pad.buttons & (1 << button) != 0 {
            buttons |= 1 << (WALK_BUTTON + 1 + index as u32);
        }
    }
    for (index, &button) in TRIGGER_BUTTONS.iter().enumerate() {
        if pad.triggers[index] {
            buttons |= 1 << button;
        }
    }
    buttons
}

/// The d-pad as the joystick's hat.
fn hat(pad: &Pad) -> u32 {
    let held = |button: u8| pad.buttons & (1 << button) != 0;
    if held(BUTTON_DPAD_UP) {
        0
    } else if held(BUTTON_DPAD_DOWN) {
        18000
    } else if held(BUTTON_DPAD_RIGHT) {
        9000
    } else if held(BUTTON_DPAD_LEFT) {
        27000
    } else {
        0xffff
    }
}

/// The joystick while a Controls row waits for a key: each button and the
/// d-pad as they are, and the left stick as one direction, the axis pushed
/// further at its end; without what was held since before the wait.
fn joystick_for_a_bind(pad: &mut Pad) -> ([u32; 6], u32, u32) {
    let (buttons, hat) = (real_buttons(pad), hat(pad));
    let [x, y] = pad.sticks[0];
    let tilt = distance(x, y);
    let before = pad.held_back.unwrap_or(HeldBack { buttons, hat: hat != 0xffff, stick: tilt >= BIND_REST });
    // A released one is free to count from the next press.
    let held = HeldBack {
        buttons: before.buttons & buttons,
        hat: before.hat && hat != 0xffff,
        stick: before.stick && tilt >= BIND_REST,
    };
    pad.held_back = Some(held);
    let mut axes = [0x8000; 6];
    if !held.stick && tilt >= BIND_TILT {
        let (axis, value) = if x.abs() >= y.abs() { (0, x) } else { (1, y) };
        axes[axis] = axis_position(value.signum());
    }
    (axes, buttons & !held.buttons, if held.hat { 0xffff } else { hat })
}

/// Whether a row of the Controls menu waits for a key.
fn bind_waiting(cpu: &Cpu) -> bool {
    cpu.r32(BIND_WAITING) != 0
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
    let waiting = bind_waiting(cpu);
    let pad = &mut cpu.host.pad;
    let now = Instant::now();
    let elapsed = (now - pad.last).as_secs_f32().min(LONGEST_STEP);
    pad.last = now;
    if waiting {
        return;
    }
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
    // While a Controls row waits, only Start (cancel) and the end of the click
    // that started the wait do anything of their own.
    let menu = opengl::menu_shown() && !bind_waiting(cpu);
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
    // The launcher's Left stick row (`mods/left_stick.rs`): 1 is *Original*.
    let light_walks = super::mod_choice(cpu, "left_stick") != Some(1);
    let (axes, buttons, hat) = if bind_waiting(cpu) {
        joystick_for_a_bind(&mut cpu.host.pad)
    } else {
        cpu.host.pad.held_back = None;
        joystick(&cpu.host.pad, opengl::menu_shown(), runs_by_default(cpu), crouch_held(cpu), light_walks)
    };
    for (index, value) in axes.iter().enumerate() {
        cpu.w32(at + 8 + 4 * index as u32, *value);
    }
    cpu.w32(at + 32, buttons);
    cpu.w32(at + 36, buttons.count_ones());
    cpu.w32(at + 40, hat);
}

/// Whether the game's settings already bind controller buttons, which the
/// port's file, run after them, must then leave alone.
fn has_pad_binds(settings: &str) -> bool {
    settings.lines().any(|line| {
        let mut words = line.split_whitespace();
        words.next().is_some_and(|word| word.eq_ignore_ascii_case("bind"))
            && words.next().is_some_and(|key| {
                let key = key.trim_matches('"').to_ascii_uppercase();
                key.starts_with("JOY") && key != "JOY14"
            })
    })
}

/// The game's `default.cfg` with the controller's default binds after it
/// (`mods/video_modes.rs` hands the engine this). The file unbinds everything,
/// so the Controls menu's *Default* button would otherwise leave the
/// controller without binds until the next start.
pub fn with_pad_binds(defaults: &[u8]) -> Vec<u8> {
    [defaults, b"\n", CONFIG.as_bytes()].concat()
}

/// What the port's binds file holds, from the game's settings (None when it
/// has none yet): the default binds, or with controller binds there, nothing
/// that would undo them.
fn pad_config(settings: Option<&str>) -> &'static str {
    if settings.is_some_and(has_pad_binds) {
        CONFIG_KEPT
    } else {
        CONFIG
    }
}

/// The controller's binds, for a game path relative to its folder: written
/// once into the port's files folder and handed to the game for its `exec`.
/// `settings` is where the game keeps its own binds (`fakk/config.cfg`).
pub fn config_file(relative: &str, settings: impl FnOnce() -> PathBuf) -> Option<&'static Path> {
    let relative = relative.replace('\\', "/");
    if !relative.trim_start_matches("./").eq_ignore_ascii_case(CONFIG_FILE) {
        return None;
    }
    CONFIG_PATH
        .get_or_init(|| {
            let folder = crate::host::launcher::files_folder().unwrap_or_else(|| PathBuf::from("."));
            let path = folder.join("fakk2-rust-pad.cfg");
            std::fs::create_dir_all(&folder).ok()?;
            let settings = std::fs::read(settings()).ok();
            std::fs::write(&path, pad_config(settings.as_deref().map(String::from_utf8_lossy).as_deref())).ok()?;
            Some(path)
        })
        .as_deref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_button_can_be_bound_while_a_row_waits() {
        for button in (0..=20).filter(|button| *button != BUTTON_START && !(11..=14).contains(button)) {
            let mut pad = Pad::default();
            joystick_for_a_bind(&mut pad);
            pad.buttons = 1 << button;
            let (_, buttons, _) = joystick_for_a_bind(&mut pad);
            assert_eq!(buttons.count_ones(), 1, "button {button}");
            assert!(buttons.trailing_zeros() < JOYSTICK_BUTTONS && buttons != 1 << WALK_BUTTON, "button {button}");
        }
        let mut pad = Pad::default();
        joystick_for_a_bind(&mut pad);
        pad.buttons = 1 << BUTTON_DPAD_LEFT;
        assert_eq!(joystick_for_a_bind(&mut pad).2, 27000);
    }

    /// The left stick's x and y as a waiting row gets them.
    fn pushed(pad: &mut Pad, x: f32, y: f32) -> (u32, u32) {
        pad.sticks[0] = [x, y];
        let axes = joystick_for_a_bind(pad).0;
        (axes[0], axes[1])
    }

    #[test]
    fn a_push_of_the_left_stick_is_one_direction_for_a_waiting_row() {
        for (stick, wanted) in [((-0.7, 0.2), (LOW, MIDDLE)), ((0.9, -0.4), (HIGH, MIDDLE)), ((0.3, -0.8), (MIDDLE, LOW)), ((0.0, 1.0), (MIDDLE, HIGH))] {
            let mut pad = Pad::default();
            assert_eq!(pushed(&mut pad, 0.0, 0.0), (MIDDLE, MIDDLE));
            assert_eq!(pushed(&mut pad, stick.0, stick.1), wanted, "{stick:?}");
        }
        let mut pad = Pad::default();
        pushed(&mut pad, 0.0, 0.0);
        assert_eq!(pushed(&mut pad, 0.4, 0.0), (MIDDLE, MIDDLE));
    }

    #[test]
    fn a_stick_held_when_the_row_began_to_wait_counts_after_the_centre() {
        let mut pad = Pad::default();
        assert_eq!(pushed(&mut pad, -1.0, 0.0), (MIDDLE, MIDDLE));
        assert_eq!(pushed(&mut pad, -1.0, 0.0), (MIDDLE, MIDDLE));
        assert_eq!(pushed(&mut pad, 0.0, 0.0), (MIDDLE, MIDDLE));
        assert_eq!(pushed(&mut pad, -1.0, 0.0), (LOW, MIDDLE));
    }

    #[test]
    fn the_button_that_opened_the_row_counts_only_after_a_release() {
        let mut pad = Pad::default();
        pad.buttons = 1 << BUTTON_SOUTH;
        assert_eq!(joystick_for_a_bind(&mut pad).1, 0);
        assert_eq!(joystick_for_a_bind(&mut pad).1, 0);
        pad.buttons = 0;
        assert_eq!(joystick_for_a_bind(&mut pad).1, 0);
        pad.buttons = 1 << BUTTON_SOUTH;
        assert_eq!(joystick_for_a_bind(&mut pad).1, 1);
    }

    #[test]
    fn controller_binds_in_the_settings_are_left_alone() {
        assert!(!has_pad_binds("unbindall\nbind w \"+forward\"\nbind JOY14 \"+speed\"\n"));
        assert!(has_pad_binds("bind w \"+forward\"\nbind JOY3 \"+use\"\n"));
        assert!(!CONFIG_KEPT.contains("JOY1 "));
        assert!(CONFIG_KEPT.contains("bind JOY14 \"+speed\""));
    }

    #[test]
    fn the_games_default_cfg_brings_the_controller_binds() {
        let text = String::from_utf8(with_pad_binds(b"unbindall\r\nbind w \"+forward\"")).unwrap();
        assert!(text.starts_with("unbindall\r\nbind w \"+forward\"\n"));
        assert!(text.ends_with(CONFIG));
    }

    #[test]
    fn the_default_binds_are_written_only_without_the_players_own() {
        assert_eq!(pad_config(None), CONFIG);
        assert_eq!(pad_config(Some("bind w \"+forward\"")), CONFIG);
        assert_eq!(pad_config(Some("bind JOY2 \"+moveup\"")), CONFIG_KEPT);
    }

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
        assert_eq!(joystick(&pad, true, true, false, true), ([0x8000; 6], 0, 0xffff));
        let (axes, buttons, hat) = joystick(&pad, false, true, false, true);
        assert_eq!(axes[0], 0xffff);
        assert_eq!(buttons, 1 | 1 << 12);
        assert_eq!(hat, 0xffff);
    }

    #[test]
    fn start_and_the_d_pad_are_not_joystick_buttons() {
        let mut pad = Pad::default();
        pad.buttons = 1 << BUTTON_START | 1 << BUTTON_DPAD_RIGHT;
        let (_, buttons, hat) = joystick(&pad, false, true, false, true);
        assert_eq!(buttons, 0);
        assert_eq!(hat, 9000);
    }

    /// The left stick's x and y axes and whether the walk button is held.
    fn left_stick(x: f32, y: f32, light_walks: bool) -> (u32, u32, bool) {
        let mut pad = Pad::default();
        pad.sticks[0] = [x, y];
        let (axes, buttons, _) = joystick(&pad, false, true, false, light_walks);
        (axes[0], axes[1], buttons & (1 << WALK_BUTTON) != 0)
    }

    /// The left stick's x and y axes while crouch is held.
    fn crouched_stick(x: f32, y: f32, light_walks: bool) -> (u32, u32) {
        let mut pad = Pad::default();
        pad.sticks[0] = [x, y];
        let (axes, _, _) = joystick(&pad, false, true, true, light_walks);
        (axes[0], axes[1])
    }

    const LOW: u32 = 1;
    const MIDDLE: u32 = 0x8000;
    const HIGH: u32 = 0xffff;

    #[test]
    fn a_full_diagonal_runs() {
        // A round stick reads about 0.71 on each axis there.
        assert_eq!(left_stick(0.707, -0.707, true), (HIGH, LOW, false));
        assert_eq!(left_stick(-0.707, 0.707, true), (LOW, HIGH, false));
        assert_eq!(left_stick(0.35, -0.35, true), (HIGH, LOW, true));
    }

    #[test]
    fn the_eight_directions_are_equal() {
        // 17 and 22 degrees off straight ahead are still ahead, 23 is diagonal.
        assert_eq!(left_stick(0.3, -0.95, true), (MIDDLE, LOW, false));
        assert_eq!(left_stick(0.375, -0.927, true), (MIDDLE, LOW, false));
        assert_eq!(left_stick(0.391, -0.921, true), (HIGH, LOW, false));
        // 67 degrees is diagonal, 68 is sideways.
        assert_eq!(left_stick(0.921, -0.391, true), (HIGH, LOW, false));
        assert_eq!(left_stick(0.927, -0.375, true), (HIGH, MIDDLE, false));
        // The dead zone is round: two small readings together can leave it.
        assert_eq!(left_stick(0.1, -0.1, true), (MIDDLE, MIDDLE, false));
        assert_eq!(left_stick(0.15, -0.15, true), (HIGH, LOW, true));
    }

    #[test]
    fn crouched_the_stick_rolls_only_near_sideways() {
        // 45 and 59 degrees off straight ahead or back still crawl.
        assert_eq!(crouched_stick(0.707, -0.707, true), (MIDDLE, LOW));
        assert_eq!(crouched_stick(0.857, -0.515, true), (MIDDLE, LOW));
        assert_eq!(crouched_stick(-0.857, 0.515, true), (MIDDLE, HIGH));
        // 61 degrees rolls, with no forward or back beside it.
        assert_eq!(crouched_stick(0.875, -0.485, true), (HIGH, MIDDLE));
        assert_eq!(crouched_stick(-0.875, 0.485, true), (LOW, MIDDLE));
        assert_eq!(crouched_stick(1.0, 0.0, true), (HIGH, MIDDLE));
        assert_eq!(crouched_stick(0.1, -0.1, true), (MIDDLE, MIDDLE));
        // *Original* stays as the game had it.
        assert_eq!(crouched_stick(0.707, -0.707, false), (axis_position(0.707), axis_position(-0.707)));
    }

    #[test]
    fn the_original_stick_takes_each_axis_by_itself() {
        let (x, y, walks) = left_stick(0.3, -0.95, false);
        assert_eq!((x, y, walks), (axis_position(0.3), axis_position(-0.95), false));
        assert!(!left_stick(0.0, -0.5, false).2);
    }

    #[test]
    fn a_light_push_walks_when_the_game_runs() {
        let mut pad = Pad::default();
        pad.sticks[0] = [0.0, -0.5];
        assert_eq!(joystick(&pad, false, true, false, true).1, 1 << WALK_BUTTON);
        // Always run off: the game walks by itself, at any tilt.
        assert_eq!(joystick(&pad, false, false, false, true).1, 0);
        pad.sticks[0] = [0.0, -0.9];
        assert_eq!(joystick(&pad, false, false, false, true).1, 0);
        // A full push runs, a resting stick holds nothing.
        assert_eq!(joystick(&pad, false, true, false, true).1, 0);
        pad.sticks[0] = [0.1, 0.0];
        assert_eq!(joystick(&pad, false, true, false, true).1, 0);
    }

    #[test]
    fn every_bound_key_is_a_button_or_the_hat() {
        for line in CONFIG.lines().filter(|line| line.starts_with("bind JOY")) {
            let number: u32 = line[8..].split(' ').next().unwrap().parse().unwrap();
            assert!(number <= JOYSTICK_BUTTONS || (24..=27).contains(&number), "{line}");
        }
    }
}
