//! No HUD on the black frames before a level's first view.
//!
//! After New Game, the client turns active (state 8) one or more frames
//! before cgame draws its first view and before the intro (the Virgil quote,
//! then the letterboxed cut-scene) takes over. Those frames drew the HUD
//! (health ring, weapon slots) on black, and on the user's PC that frame
//! stayed up for about a second while the intro started (user, 2026-11-28).
//! The original's recording goes from the menu to black to the quote, with
//! no HUD (walkthrough video, seconds 3-6).
//!
//! The engine's UI frame (`fakk2.exe` 0x40af50, reached only by a jump from
//! the frame function 0x424150, which is hooked here: it sets the frame up
//! through the renderer and goes on into 0x40af50) shows the HUD menus when the
//! `ui_hud` flag (0x4df7b8, set by the `ui_hud` command at 0x40e010) is on,
//! the client is active and no menu or console is up, and hides them
//! otherwise. Until cgame has drawn a view in this level (its CalcFov ran:
//! `field_of_view` calls `view_drawn`), the flag reads off for that call, so the
//! hiding branch runs. The flag is put back afterwards unless the game
//! turned it on meanwhile (the UI frame runs no console commands, so a
//! `ui_hud 0` can't arrive inside it).

use crate::code::*;
use recomp_runtime::Cpu;
use std::cell::Cell;

/// The `ui_hud` flag.
const UI_HUD: u32 = 0x4df7b8;
/// The client's connection state; 8 is active (in a level).
const CLIENT_STATE: u32 = 0xb06160;
const ACTIVE: u32 = 8;

thread_local! {
    /// Whether cgame drew a view since the client last became active.
    static VIEW_SEEN: Cell<bool> = const { Cell::new(false) };
}

pub fn view_drawn() {
    VIEW_SEEN.with(|seen| seen.set(true));
}

/// Whether the HUD has to stay hidden for this frame.
fn hold_back(state: u32, view_seen: bool) -> bool {
    state == ACTIVE && !view_seen
}

pub fn f_00424150(cpu: &mut Cpu) {
    let state = cpu.r32(CLIENT_STATE);
    if state != ACTIVE {
        VIEW_SEEN.with(|seen| seen.set(false));
    }
    let hud = cpu.r32(UI_HUD);
    if hud == 0 || !hold_back(state, VIEW_SEEN.with(Cell::get)) {
        o_00424150(cpu);
        return;
    }
    cpu.w32(UI_HUD, 0);
    o_00424150(cpu);
    if cpu.r32(UI_HUD) == 0 {
        cpu.w32(UI_HUD, hud);
    }
}

#[cfg(test)]
mod tests {
    use super::hold_back;

    #[test]
    fn hidden_only_when_active_before_the_first_view() {
        assert!(hold_back(8, false));
        assert!(!hold_back(8, true));
        // Loading (primed) and the menus aren't touched.
        assert!(!hold_back(7, false));
        assert!(!hold_back(4, false));
    }
}
