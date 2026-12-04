//! The launcher's *Left stick* row: how the controller's left stick walks.
//!
//! The engine takes the left stick as arrow keys, on or off past a small
//! threshold, so the original moves Julie at one speed however far the stick
//! is pushed. *Light push walks* (the default) makes a light push (up to 85% of
//! the way from the centre, in any direction) walk and a full push run, for the
//! jump-and-run parts (user, 2026-11-29, as Drakan's gentler left stick), and
//! gives the eight directions equal shares of the stick's circle. While crouch
//! is held, a diagonal would be a sideways roll, so the stick only rolls within
//! 30 degrees of straight sideways and crawls forward or back otherwise (user,
//! 2026-12-04). The runtime does it in `host/gamepad.rs`, walking by holding a
//! joystick button bound to `+speed` and reading `cl_run` to know whether the
//! game runs. *Original* leaves the stick as the game had it. This file holds
//! only the setting.
//!
//! launcher-choice: Left stick = *Light push walks | Original
