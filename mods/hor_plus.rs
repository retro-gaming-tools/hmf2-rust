//! Hor+ widescreen: a wide screen shows what 4:3 shows, and more at the sides.
//!
//! cgame's CalcFov (`cgamex86.dll` 0x3002b4b0 in the file, 0x1202b4b0 as the
//! recompile loads the DLL at 0x12000000; Quake 3's) takes the
//! horizontal field of view (`cg_fov`, 90) and derives the vertical one from
//! the view's width and height, so at 16:9 the width stayed as at 4:3 and the
//! top and bottom were cut off (Vert-; user's screenshots at 1920x1080 and
//! 4:3, 2026-11-27, as Drakan had). After it, both angles are widened by the
//! screen's aspect over 4:3: the vertical angle is then the 4:3 one, and
//! letterboxed cut-scenes keep their own shape, only wider.
//!
//! The full widening takes the 90 degrees of 4:3 to about 106 at 16:9, which
//! stretches the sides when the camera turns (user, 2026-11-27: "fisheye").
//! The launcher's *Field of view* row caps the horizontal angle: *100
//! degrees* by default, which cuts a thin strip off the top and bottom at
//! 16:9; *Full height* widens without a cap. A narrower view (zoom) is never
//! capped, and 4:3 screens are unchanged.
//!
//! launcher-choice: Field of view = 90 degrees | 95 degrees | *100 degrees | 105 degrees | Full height

use crate::code::*;
use recomp_runtime::{host, Cpu};

/// The row's caps on the horizontal angle, in degrees; past the end, none.
const FOV_CAPS: [f64; 4] = [90.0, 95.0, 100.0, 105.0];
/// The row's marked value (*100 degrees*).
const FOV_DEFAULT: usize = 2;

/// The frame's width and height (`fakk2.exe`'s glconfig).
const VIDEO_WIDTH: u32 = 0xb12868;
const VIDEO_HEIGHT: u32 = 0xb1286c;
/// cg.refdef's fov_x and fov_y, in degrees, which CalcFov writes (0x301f4958
/// in the file, loaded at 0x12000000).
const REFDEF_FOV_X: u32 = 0x121f4958;
const REFDEF_FOV_Y: u32 = 0x121f495c;

/// An angle (degrees) whose tangent of the half is `factor` times larger.
fn widen(degrees: f32, factor: f64) -> f32 {
    let half = (degrees as f64 / 2.0).to_radians();
    ((half.tan() * factor).atan() * 2.0).to_degrees() as f32
}

/// How much wider than 4:3 the screen is; 1 for 4:3 and narrower screens.
fn factor(width: u32, height: u32) -> f64 {
    if width == 0 || height == 0 {
        return 1.0;
    }
    (width as f64 / height as f64 / (4.0 / 3.0)).max(1.0)
}

/// `wider`, lowered so that `fov_x` grows to at most `cap` degrees; never
/// below 1, so a view already wider than the cap stays as the game set it.
fn capped(wider: f64, fov_x: f32, cap: Option<f64>) -> f64 {
    let Some(cap) = cap else { return wider };
    let now = (fov_x as f64 / 2.0).to_radians().tan();
    let most = (cap / 2.0).to_radians().tan();
    if now <= 0.0 {
        return wider;
    }
    wider.min(most / now).max(1.0)
}

pub fn f_1202b4b0(cpu: &mut Cpu) {
    o_1202b4b0(cpu);
    // cgame is drawing a view of the level: the HUD may show (`first_view_hud`).
    crate::mods::first_view_hud::view_drawn();
    let full = factor(cpu.r32(VIDEO_WIDTH), cpu.r32(VIDEO_HEIGHT));
    let cap = FOV_CAPS.get(host::mod_choice(cpu, "hor_plus").unwrap_or(FOV_DEFAULT)).copied();
    let wider = capped(full, f32::from_bits(cpu.r32(REFDEF_FOV_X)), cap);
    if wider > 1.0 {
        for at in [REFDEF_FOV_X, REFDEF_FOV_Y] {
            let degrees = f32::from_bits(cpu.r32(at));
            cpu.w32(at, widen(degrees, wider).to_bits());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{capped, factor, widen};

    #[test]
    fn the_cap_limits_the_horizontal_angle() {
        let wider = capped(factor(1920, 1080), 90.0, Some(100.0));
        assert!((widen(90.0, wider) - 100.0).abs() < 0.01);
        // No cap: the full 106 degrees.
        assert!((widen(90.0, capped(factor(1920, 1080), 90.0, None)) - 106.26).abs() < 0.05);
        // A zoomed view stays under the cap and gets the full widening.
        assert_eq!(capped(factor(1920, 1080), 40.0, Some(100.0)), factor(1920, 1080));
        // A view wider than the cap isn't narrowed.
        assert_eq!(capped(factor(1920, 1080), 110.0, Some(100.0)), 1.0);
    }

    #[test]
    fn four_by_three_stays() {
        assert_eq!(factor(1024, 768), 1.0);
        assert_eq!(factor(1280, 1024), 1.0);
    }

    #[test]
    fn sixteen_by_nine_gets_the_vertical_angle_of_four_by_three() {
        // cg_fov 90 at 16:9: Quake 3 derives fov_y from the 16:9 view.
        let wider = factor(1920, 1080);
        let fov_y_169 = (((45f64).to_radians().tan() * 1080.0 / 1920.0).atan() * 2.0).to_degrees() as f32;
        let fov_y_43 = (((45f64).to_radians().tan() * 3.0 / 4.0).atan() * 2.0).to_degrees() as f32;
        assert!((widen(fov_y_169, wider) - fov_y_43).abs() < 0.01);
        // The horizontal angle grows to about 106 degrees.
        assert!((widen(90.0, wider) - 106.26).abs() < 0.05);
    }
}
