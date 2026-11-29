//! Keeps the menu's pointer on the menu.
//!
//! The engine draws its menus in a 640x480 box centred in the frame, and the
//! port scales that box up to the window (`opengl::menu_rect`), the pointer
//! with it. `CL_MouseEvent` (`fakk2.exe` 0x41e100, cdecl `(dx, dy)`) moves the
//! menu's pointer by the mouse's travel and clamps it to the whole frame
//! (0 to the video size), as the original does. At a wider frame than the
//! box, scaled up, the part of the frame outside the box lies off screen, so
//! the pointer would vanish there: it's clamped to the box instead. In play
//! (the menu flag clear) nothing changes.

use crate::code::*;
use recomp_runtime::Cpu;

/// Non-zero while a menu takes the mouse.
const MENU_ACTIVE: u32 = 0xc9f2d8;
/// The menu pointer's x and y, in frame pixels.
const POINTER_X: u32 = 0xb18360;
const POINTER_Y: u32 = 0xb18364;
/// The frame's width and height.
const VIDEO_WIDTH: u32 = 0xb12868;
const VIDEO_HEIGHT: u32 = 0xb1286c;
/// The menu box's size.
const MENU: (i32, i32) = (640, 480);

pub fn f_0041e100(cpu: &mut Cpu) {
    o_0041e100(cpu);
    if cpu.r32(MENU_ACTIVE) == 0 {
        return;
    }
    let (width, height) = (cpu.r32(VIDEO_WIDTH) as i32, cpu.r32(VIDEO_HEIGHT) as i32);
    let (left, top) = (((width - MENU.0) / 2).max(0), ((height - MENU.1) / 2).max(0));
    let x = (cpu.r32(POINTER_X) as i32).clamp(left, left + MENU.0.min(width));
    let y = (cpu.r32(POINTER_Y) as i32).clamp(top, top + MENU.1.min(height));
    cpu.w32(POINTER_X, x as u32);
    cpu.w32(POINTER_Y, y as u32);
}
