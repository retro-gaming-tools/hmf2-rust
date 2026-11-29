//! The launcher's *Resolution* row: the size the game draws at.
//!
//! *Screen* is the display's desktop size. The others are fixed sizes, for a
//! slower graphics card or a window. The loader reads the chosen value's name
//! (`loader::chosen_size`) and puts it into `recompCommand`'s
//! `{desktop-width}` and `{desktop-height}` (`r_mode -1` with
//! `r_customwidth`/`r_customheight`). The picture is letterboxed to the
//! window, so any size works on any screen. For now this stands in for the
//! game's own resolution list (`ui/options.urc`, six 4:3 modes), which is to
//! get these sizes once the game runs well (user, 2026-11-25). This file
//! holds only the row.
//!
//! launcher-choice: Resolution = *Screen | 1280 x 720 | 1600 x 900 | 1920 x 1080 | 2560 x 1440 | 3840 x 2160 | 1024 x 768 | 1280 x 960 | 1600 x 1200
