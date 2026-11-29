//! Drop-down lists that open with a click and pick with a second click.
//!
//! The menus' drop-downs (Video: Farbtiefe, Texturdetail...) are pull-down
//! menus: press on the arrow, move to an entry while holding the button,
//! release there. The release closes the list wherever it happens, so a
//! click shows it only for a moment, and a second click can't pick anything
//! (user, 2026-11-25: "nothing can be selected as it closes again"). Players
//! click twice.
//!
//! So a click (released soon, the pointer hardly moved) that opened a list
//! doesn't end there: its release is kept from the engine, which still sees
//! the button held and leaves the list open while the pointer moves over it.
//! The next click's press changes nothing for the engine, and its release
//! ends the "drag": the list picks the entry under the pointer, or closes
//! outside it. A real drag (held longer, or moved) works as before.
//!
//! While a list is open it holds the UI's mouse capture. `IN_MouseEvent`
//! (`fakk2.exe` 0x457490, cdecl `(buttons)`, the Win32 mouse path: bit 0
//! left, 1 right, 2 middle) compares the buttons with the last ones at
//! 0x7291d0 and queues a key event for each change.

use crate::code::*;
use recomp_runtime::Cpu;
use std::cell::Cell;
use std::time::{Duration, Instant};

/// The UI's desktop widget, and where it keeps the widget holding the mouse
/// capture (itself when none).
const DESKTOP: u32 = 0x9b0e50;
const DESKTOP_CAPTURE: u32 = 0x188;
/// The buttons `IN_MouseEvent` saw last.
const LAST_BUTTONS: u32 = 0x7291d0;
/// The menu pointer's position, in frame pixels.
const POINTER_X: u32 = 0xb18360;
const POINTER_Y: u32 = 0xb18364;
const LEFT: u32 = 1;
/// A press released sooner than this, with the pointer moved less than
/// `CLICK_MOVE` pixels, is a click.
const CLICK_TIME: Duration = Duration::from_millis(400);
const CLICK_MOVE: i32 = 6;

#[derive(Clone, Copy, PartialEq)]
enum State {
    Idle,
    /// The left button went down: when, and where the pointer was.
    Pressed(Instant, (i32, i32)),
    /// A click opened a list; the engine still sees the button held. True
    /// once the second click's press has come.
    Holding(bool),
}

thread_local! {
    static STATE: Cell<State> = const { Cell::new(State::Idle) };
}

/// `UIPulldownMenu`'s vtable, set by its constructor (0x4bd310).
const PULLDOWN_VTABLE: u32 = 0x4d67ac;

/// Whether an open drop-down holds the mouse. Buttons hold it too while
/// pressed and act on the release, so only a drop-down counts (user,
/// 2026-11-25: with any holder, every button needed two clicks).
fn captured(cpu: &Cpu) -> bool {
    let holder = cpu.r32(DESKTOP + DESKTOP_CAPTURE);
    holder != 0 && holder != DESKTOP && cpu.r32(holder) == PULLDOWN_VTABLE
}

fn pointer(cpu: &Cpu) -> (i32, i32) {
    (cpu.r32(POINTER_X) as i32, cpu.r32(POINTER_Y) as i32)
}

pub fn f_00457490(cpu: &mut Cpu) {
    let at = cpu.esp + 4;
    let buttons = cpu.r32(at);
    let left = buttons & LEFT != 0;
    let was_left = cpu.r32(LAST_BUTTONS) & LEFT != 0;
    let state = STATE.with(Cell::get);
    let next = match state {
        State::Idle if left && !was_left => State::Pressed(Instant::now(), pointer(cpu)),
        State::Pressed(when, from) if !left => {
            let (x, y) = pointer(cpu);
            let click = when.elapsed() < CLICK_TIME && (x - from.0).abs() < CLICK_MOVE && (y - from.1).abs() < CLICK_MOVE;
            if click && captured(cpu) {
                // Keep the list open: the engine sees the button still down.
                cpu.w32(at, buttons | LEFT);
                State::Holding(false)
            } else {
                State::Idle
            }
        }
        State::Pressed(..) => state,
        State::Holding(_) if !captured(cpu) => State::Idle,
        // The second click's press: still down, as far as the engine knows.
        State::Holding(_) if left => State::Holding(true),
        // Between the clicks: the engine keeps seeing the button held.
        State::Holding(false) => {
            cpu.w32(at, buttons | LEFT);
            State::Holding(false)
        }
        // The second click's release reaches the engine: the list picks.
        State::Holding(true) => State::Idle,
        State::Idle => State::Idle,
    };
    STATE.with(|s| s.set(next));
    o_00457490(cpu);
}
