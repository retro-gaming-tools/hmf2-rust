//! The launcher's *Left stick* row: how the controller's left stick walks.
//!
//! The engine takes the left stick as arrow keys, on or off past a small
//! threshold, so the original moves Julie at one speed however far the stick
//! is pushed. *Light push walks* (the default) makes a light push (up to 85%)
//! walk and a full push run, for the jump-and-run parts (user, 2026-11-29, as
//! Drakan's gentler left stick). The runtime does it in `host/gamepad.rs` by
//! holding a joystick button bound to `+speed`, reading `cl_run` to know which
//! way it turns. *Original* leaves the stick as the game had it. This file
//! holds only the setting.
//!
//! launcher-choice: Left stick = *Light push walks | Original
