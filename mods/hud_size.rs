//! The HUD's size at large resolutions, chosen in the game with F8.
//!
//! The engine draws each HUD piece (health and power in the top left, the
//! weapons in the top right) in its own viewport and scissor, in screen
//! pixels: at 1920x1080 the HUD is less than half its size at 640x480. The
//! runtime scales those viewports in play frames (`host/opengl.rs`,
//! `hud_rect`), each about the edge or middle it sits nearest to. As in
//! Drakan (user, 2026-11-25): *100%* covers the same share of the screen's
//! height as the original at 640x480, the others are relative to that, and
//! *Original* keeps the pixel size. F8 in the game steps to the next size and
//! names it in a note at the top; the choice is kept in `settings.ini` for the
//! next start, and `--mod=hud_size:125%` sets it from the command line. This
//! file holds only the setting.
//!
//! setting-choice: HUD size = Original | 75% | *100% | 125% | 150%
