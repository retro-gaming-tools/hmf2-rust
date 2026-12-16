//! The window, through SDL3, which is loaded when the game starts. Without it
//! the game still runs, with no window, for tests.

use crate::cpu::Cpu;
use crate::host::{gamepad, hotkeys};
use crate::host::gl::{self, Cover, Gl};
use crate::sys;
use std::collections::VecDeque;
use std::ffi::{c_char, c_int, c_void, CString};
use std::time::{Duration, Instant};

mod dialog;

const INIT_VIDEO: u32 = 0x20;
const INIT_GAMEPAD: u32 = 0x2000;
const WINDOW_FULLSCREEN: u64 = 0x1;
const WINDOW_OPENGL: u64 = 0x2;
const WINDOW_RESIZABLE: u64 = 0x20;
/// The window gets the screen's own pixels on a scaled desktop (Wayland,
/// macOS), instead of a smaller picture that the system stretches.
const WINDOW_HIGH_PIXEL_DENSITY: u64 = 0x2000;
const GL_CONTEXT_MAJOR_VERSION: c_int = 17;
const GL_CONTEXT_MINOR_VERSION: c_int = 18;
const GL_CONTEXT_PROFILE_MASK: c_int = 20;
/// FAKK 2 draws with OpenGL 1.x itself (`opengl.rs` passes its calls on), so
/// the window's context is a compatibility one, which still has 3.3 for the
/// runtime's own drawing. macOS has no such context: there it's the legacy 2.1.
const GL_CONTEXT_PROFILE_COMPATIBILITY: c_int = 2;
const GL_DEPTH_SIZE: c_int = 6;
const GL_STENCIL_SIZE: c_int = 7;
/// Where an SDL_Surface keeps its pixels.
const SURFACE_PIXELS: usize = 24;
const LOGICAL_LETTERBOX: c_int = 2;
const PIXELFORMAT_RGB565: u32 = 0x1515_1002;
const PIXELFORMAT_RGBA32: u32 = 0x1676_2004;
const PIXELFORMAT_XRGB8888: u32 = 0x1616_1804;
const ICON_SIZE: c_int = 64;
const TEXTUREACCESS_STREAMING: c_int = 1;
const EVENT_QUIT: u32 = 0x100;
const EVENT_KEY_DOWN: u32 = 0x300;
const EVENT_KEY_UP: u32 = 0x301;
const EVENT_MOUSE_MOTION: u32 = 0x400;
const EVENT_MOUSE_BUTTON_DOWN: u32 = 0x401;
const EVENT_MOUSE_BUTTON_UP: u32 = 0x402;
const EVENT_GAMEPAD_AXIS: u32 = 0x650;
const EVENT_GAMEPAD_BUTTON_DOWN: u32 = 0x651;
const EVENT_GAMEPAD_BUTTON_UP: u32 = 0x652;
const EVENT_GAMEPAD_ADDED: u32 = 0x653;
const EVENT_GAMEPAD_REMOVED: u32 = 0x654;
const WINDOW_SCALE: c_int = 2;
const WIDTH: c_int = crate::host::GAME_WIDTH as c_int;
const HEIGHT: c_int = crate::host::GAME_HEIGHT as c_int;
/// Longer than a frame at 30 a second, so a game that flips is shown only at its flips.
const NOT_FLIPPING: Duration = Duration::from_millis(50);
/// How often a game that draws to the front buffer without flipping is shown.
const REFRESH: Duration = Duration::from_micros(16_667);
/// The refresh assumed when the display doesn't say, or there's no window.
pub const DEFAULT_REFRESH: Duration = REFRESH;
const EVENT_MOUSE_WHEEL: u32 = 0x403;
const MK_LBUTTON: u32 = 1;
const MK_RBUTTON: u32 = 2;
const MK_MBUTTON: u32 = 0x10;
const WM_MBUTTONDOWN: u32 = 0x207;
const WM_MBUTTONUP: u32 = 0x208;
const WM_MOUSEWHEEL: u32 = 0x20a;
/// One notch of a wheel, as Windows counts it.
const WHEEL_DELTA: f32 = 120.0;
const WM_KEYDOWN: u32 = 0x100;
const WM_KEYUP: u32 = 0x101;
const WM_CHAR: u32 = 0x102;
const WM_MOUSEMOVE: u32 = 0x200;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONUP: u32 = 0x202;
const WM_RBUTTONDOWN: u32 = 0x204;
const WM_RBUTTONUP: u32 = 0x205;
/// How long a note from `host::show_note` stays on screen.
const NOTE_TIME: std::time::Duration = std::time::Duration::from_secs(3);
const BLEND_NONE: u32 = 0;
const BLEND_ALPHA: u32 = 1;
const MESSAGEBOX_ERROR: u32 = 0x10;

/// An SDL_Event is a union of at most 128 bytes.
#[repr(C, align(8))]
pub(crate) struct Event(pub(crate) [u8; 128]);

impl Event {
    pub(crate) fn u32_at(&self, at: usize) -> u32 {
        u32::from_le_bytes(self.0[at..at + 4].try_into().unwrap())
    }
    pub(crate) fn f32_at(&self, at: usize) -> f32 {
        f32::from_bits(self.u32_at(at))
    }
    fn set_f32(&mut self, at: usize, value: f32) {
        self.0[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
}

/// The window drawn with OpenGL, which Glide then draws with too. Pictures
/// reach the window as textures, and the frame counter and the dialog are
/// drawn by SDL into a surface that goes over them.
struct GlScreen {
    gl: &'static Gl,
    cover: Cover,
    /// For pictures that come as pixels: DirectDraw's, or the rasterizer's.
    frame: u32,
    /// The surface's pixels on the card.
    overlay: u32,
    /// 640x480, drawn to through `Video::renderer`.
    surface: Pointer,
    /// The texture last shown, which the dialog dims.
    shown: u32,
    /// Whether the surface went over it.
    overlay_shown: bool,
    /// The overlay's pixels (`Video::hud`) on the card.
    hud_texture: u32,
    /// Whether the overlay goes over the picture.
    hud_shown: bool,
    swap: unsafe extern "C" fn(Pointer) -> bool,
    /// SDL_GL_GetProcAddress, for the game's own OpenGL calls.
    address: unsafe extern "C" fn(*const c_char) -> Pointer,
    /// Where a game that draws with OpenGL itself draws (`set_game_size`).
    target: Option<GameTarget>,
    size: unsafe extern "C" fn(Pointer, *mut c_int, *mut c_int) -> bool,
    size_in_pixels: unsafe extern "C" fn(Pointer, *mut c_int, *mut c_int) -> bool,
    flush: unsafe extern "C" fn(Pointer) -> bool,
}

/// What to put in the window.
enum Picture {
    /// A texture, with the game's top row first.
    Texture(u32),
    /// Pixels: their size, OpenGL format and type.
    Pixels(*const c_void, c_int, c_int, u32, u32),
    /// What was shown last.
    Last,
}

impl GlScreen {
    /// Makes the window's OpenGL context and what drawing to it needs. None,
    /// with the reason printed, if this machine's OpenGL won't do. Software
    /// OpenGL is turned down unless `forced`, since the rasterizer is faster.
    unsafe fn open(library: Pointer, window: Pointer, forced: bool) -> Option<(GlScreen, Pointer, bool)> {
        let create_context: unsafe extern "C" fn(Pointer) -> Pointer = symbol(library, "SDL_GL_CreateContext");
        let destroy_context: unsafe extern "C" fn(Pointer) -> bool = symbol(library, "SDL_GL_DestroyContext");
        let address: unsafe extern "C" fn(*const c_char) -> Pointer = symbol(library, "SDL_GL_GetProcAddress");
        let set_interval: unsafe extern "C" fn(c_int) -> bool = symbol(library, "SDL_GL_SetSwapInterval");
        let create_surface: unsafe extern "C" fn(c_int, c_int, u32) -> Pointer = symbol(library, "SDL_CreateSurface");
        let software_renderer: unsafe extern "C" fn(Pointer) -> Pointer = symbol(library, "SDL_CreateSoftwareRenderer");
        let context = create_context(window);
        // The OpenGL driver may have put in its own fault handlers.
        crate::sys::catch_faults();
        if context.is_null() {
            println!("no OpenGL context here, so the processor draws");
            return None;
        }
        let made = (|| {
            let gl = Gl::load(address)?;
            let (renderer, version) = (gl.string(gl::RENDERER), gl.string(gl::VERSION));
            let lower = renderer.to_lowercase();
            if !forced && ["llvmpipe", "softpipe", "swrast", "software"].iter().any(|name| lower.contains(name)) {
                println!("OpenGL here is software ({renderer}), so the processor draws");
                return None;
            }
            println!("OpenGL {version} on {renderer}");
            // Anti-aliasing's functions (`GameTarget::bind`); without them the game draws plainly.
            if recomp_msaa::load(address).is_none() {
                crate::runlog::line("anti-aliasing: this OpenGL has no multisampled frame buffers");
            }
            let cover = match Cover::new(&gl) {
                Ok(cover) => cover,
                Err(problem) => {
                    println!("OpenGL can't be used, so the processor draws: {problem}");
                    return None;
                }
            };
            let surface = create_surface(WIDTH, HEIGHT, PIXELFORMAT_RGBA32);
            let renderer = if surface.is_null() { surface } else { software_renderer(surface) };
            if renderer.is_null() {
                return None;
            }
            let (frame, overlay, hud_texture) = (gl.texture(gl::LINEAR), gl.texture(gl::NEAREST), gl.texture(gl::NEAREST));
            let screen = GlScreen {
                gl: Box::leak(Box::new(gl)),
                cover,
                frame,
                overlay,
                surface,
                shown: 0,
                overlay_shown: false,
                hud_texture,
                hud_shown: false,
                swap: symbol(library, "SDL_GL_SwapWindow"),
                address,
                target: None,
                size: symbol(library, "SDL_GetWindowSize"),
                size_in_pixels: symbol(library, "SDL_GetWindowSizeInPixels"),
                flush: symbol(library, "SDL_FlushRenderer"),
            };
            Some((screen, renderer))
        })();
        let Some((screen, renderer)) = made else {
            destroy_context(context);
            return None;
        };
        let vsync = if std::env::var_os("RECOMP_NO_VSYNC").is_none() {
            set_interval(1)
        } else {
            set_interval(0);
            false
        };
        Some((screen, renderer, vsync))
    }

    /// Swaps the window's buffers and binds the game's frame buffer again, if it
    /// has one. The caller leaves the window's own bound after drawing: Cocoa
    /// needs it bound during the swap.
    unsafe fn swap_window(&mut self, window: Pointer) {
        (self.swap)(window);
        if let Some(target) = self.target.as_mut() {
            target.bind(self.gl);
        }
    }

    /// The overlay's pixels, for `GameTarget::present`: the cover that draws
    /// them, their texture, the pixels, and their size.
    fn hud_pixels(&self, hud: &recomp_hud::Hud) -> Option<(&Cover, u32, *const c_void, (c_int, c_int))> {
        let pixels = hud.pixels()?;
        Some((&self.cover, self.hud_texture, pixels.data, (pixels.width, pixels.height)))
    }

    /// Where the picture is in a window of this size: x, y, width and height.
    fn area(&self, window: Pointer, in_pixels: bool) -> (c_int, c_int, c_int, c_int) {
        let (mut width, mut height) = (0, 0);
        unsafe { (if in_pixels { self.size_in_pixels } else { self.size })(window, &mut width, &mut height) };
        gl::letterbox((width, height), (WIDTH, HEIGHT))
    }
}

type Pointer = *mut c_void;

/// A display mode's size in pixels. On a scaled Wayland desktop SDL gives the
/// size in the desktop's units (2560x1600 at 150% is 1707x1067) and the pixels
/// per unit beside it. The product can end in a half (1707 x 1.5), and screens
/// have even sizes, so it goes to the nearest even number.
fn in_pixels(width: i32, height: i32, density: f32) -> (i32, i32) {
    if density <= 1.0 {
        return (width, height);
    }
    let even = |units: i32| (units as f32 * density / 2.0).round() as i32 * 2;
    (even(width), even(height))
}

#[cfg(test)]
#[test]
fn a_scaled_desktops_size_is_its_screens_pixels() {
    // 2560x1600 at 150%, with the density as set or as the sizes give it.
    assert_eq!(in_pixels(1707, 1067, 1.5), (2560, 1600));
    assert_eq!(in_pixels(1707, 1067, 2560.0 / 1707.0), (2560, 1600));
    assert_eq!(in_pixels(2048, 1280, 1.25), (2560, 1600));
    assert_eq!(in_pixels(1463, 914, 1.75), (2560, 1600));
    assert_eq!(in_pixels(1093, 614, 1.25), (1366, 768));
    // Unscaled, whatever the screen's size.
    assert_eq!(in_pixels(1365, 767, 1.0), (1365, 767));
}

/// The primary display's desktop size in pixels, before the game opens its
/// window, or None without a display.
pub fn desktop_size() -> Option<(i32, i32)> {
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return None;
        }
        let init: unsafe extern "C" fn(u32) -> bool = symbol(library, "SDL_Init");
        if !init(INIT_VIDEO) {
            return None;
        }
        let primary: unsafe extern "C" fn() -> u32 = symbol(library, "SDL_GetPrimaryDisplay");
        let desktop: unsafe extern "C" fn(u32) -> *const DisplayMode = symbol(library, "SDL_GetDesktopDisplayMode");
        let mode = desktop(primary()).as_ref()?;
        (mode.width > 0 && mode.height > 0).then(|| in_pixels(mode.width, mode.height, mode.pixel_density))
    }
}

pub(crate) unsafe fn symbol<T: Copy>(library: Pointer, name: &str) -> T {
    let found = sys::symbol(library, name);
    assert!(!found.is_null(), "this SDL3 has no {name}");
    std::mem::transmute_copy(&found)
}

pub struct Video {
    window: Pointer,
    /// Draws to the window, or with OpenGL to the surface that goes over the picture.
    renderer: Pointer,
    texture: Pointer,
    gl: Option<GlScreen>,
    last_present: Instant,
    /// The last frame shown: whether it was Glide's, and its swap or flip count.
    shown_frame: Option<(bool, u64)>,
    stats: bool,
    /// A short line over the game and when it began (`host::show_note`).
    note: Option<(String, Instant)>,
    frame_times: VecDeque<f32>,
    /// The frame counter and notes, drawn by the `recomp-hud` crate.
    hud: Option<recomp_hud::Hud>,
    fullscreen: bool,
    /// Whether presenting waits for the display's refresh.
    vsync: bool,
    set_swap_interval: unsafe extern "C" fn(c_int) -> bool,
    set_render_vsync: unsafe extern "C" fn(Pointer, c_int) -> bool,
    display_for_window: unsafe extern "C" fn(Pointer) -> u32,
    display_mode: unsafe extern "C" fn(u32) -> *const DisplayMode,
    /// Mouse buttons held, as SDL numbers them, one bit each.
    buttons: u32,
    /// True while the game holds the cursor in place during a drag, so the
    /// pointer follows the mouse's movement rather than its position.
    relative: bool,
    /// Movement below a game pixel, kept for the next event.
    remainder: (f32, f32),
    /// A wheel's travel short of a whole notch, in Windows' units.
    wheel: f32,
    set_relative: unsafe extern "C" fn(Pointer, bool) -> bool,
    to_window: unsafe extern "C" fn(Pointer, f32, f32, *mut f32, *mut f32) -> bool,
    warp_mouse: unsafe extern "C" fn(Pointer, f32, f32),
    create_texture: unsafe extern "C" fn(Pointer, u32, c_int, c_int, c_int) -> Pointer,
    update_texture: unsafe extern "C" fn(Pointer, *const c_void, *const c_void, c_int) -> bool,
    render_clear: unsafe extern "C" fn(Pointer) -> bool,
    render_texture: unsafe extern "C" fn(Pointer, Pointer, *const c_void, *const c_void) -> bool,
    set_texture_blend: unsafe extern "C" fn(Pointer, u32) -> bool,
    destroy_texture: unsafe extern "C" fn(Pointer),
    render_present: unsafe extern "C" fn(Pointer) -> bool,
    poll_event: unsafe extern "C" fn(*mut Event) -> bool,
    convert_coordinates: unsafe extern "C" fn(Pointer, *mut Event) -> bool,
    set_fullscreen: unsafe extern "C" fn(Pointer, bool) -> bool,
    /// What a key gives on the player's layout with the modifiers held
    /// (SDL_GetKeyFromScancode; its scancode and key-event arguments).
    key_from_scancode: unsafe extern "C" fn(c_int, u16, bool) -> u32,
    open_gamepad: unsafe extern "C" fn(u32) -> Pointer,
    set_blend: unsafe extern "C" fn(Pointer, u32) -> bool,
    set_color: unsafe extern "C" fn(Pointer, u8, u8, u8, u8) -> bool,
    fill_rect: unsafe extern "C" fn(Pointer, *const f32) -> bool,
    draw_line: unsafe extern "C" fn(Pointer, f32, f32, f32, f32) -> bool,
    debug_text: unsafe extern "C" fn(Pointer, f32, f32, *const c_char) -> bool,
    set_scale: unsafe extern "C" fn(Pointer, f32, f32) -> bool,
    show_cursor: unsafe extern "C" fn() -> bool,
    hide_cursor: unsafe extern "C" fn() -> bool,
    set_window_size: unsafe extern "C" fn(Pointer, c_int, c_int) -> bool,
    /// The window's pixels per unit of its size.
    pixel_density: unsafe extern "C" fn(Pointer) -> f32,
}

impl Video {
    /// Opens the window, or returns None if SDL3 isn't there or has no display.
    pub fn open(title: &str, icon: &'static [u8]) -> Option<Video> {
        if std::env::var_os("RECOMP_HEADLESS").is_some() {
            return None;
        }
        unsafe {
            let library = sys::open_sdl();
            if library.is_null() {
                return None;
            }
            let init: unsafe extern "C" fn(u32) -> bool = symbol(library, "SDL_Init");
            let create_window: unsafe extern "C" fn(*const c_char, c_int, c_int, u64) -> Pointer = symbol(library, "SDL_CreateWindow");
            let create_renderer: unsafe extern "C" fn(Pointer, *const c_char) -> Pointer = symbol(library, "SDL_CreateRenderer");
            let set_logical: unsafe extern "C" fn(Pointer, c_int, c_int, c_int) -> bool = symbol(library, "SDL_SetRenderLogicalPresentation");
            let create_texture: unsafe extern "C" fn(Pointer, u32, c_int, c_int, c_int) -> Pointer = symbol(library, "SDL_CreateTexture");
            let hide_cursor: unsafe extern "C" fn() -> bool = symbol(library, "SDL_HideCursor");
            // Relative mode (the window holds the mouse) moves by the system's
            // pointer speed and acceleration, not raw counts, which feel slow.
            let set_hint: unsafe extern "C" fn(*const c_char, *const c_char) -> bool = symbol(library, "SDL_SetHint");
            set_hint(c"SDL_MOUSE_RELATIVE_SYSTEM_SCALE".as_ptr(), c"1".as_ptr());
            if !init(INIT_VIDEO) {
                return None;
            }
            init(INIT_GAMEPAD); // The game runs without one.
            let name = CString::new(title).unwrap();
            // The window is drawn with OpenGL, so that Glide can draw on the
            // graphics card, unless the player chose the processor with
            // `RECOMP_GLIDE=cpu` or OpenGL 3.3 isn't to be had. `gpu` takes
            // software OpenGL too, for tests.
            let choice = std::env::var("RECOMP_GLIDE").unwrap_or_default();
            let mut window = std::ptr::null_mut();
            let mut screen = None;
            // The launcher, or --fullscreen, can ask for fullscreen. The window is made that
            // way: switched afterwards, it shows as a window, off to one side, until the
            // game first reads its events (Incubation; user, 2026-12-04).
            let fullscreen = std::env::var_os("RECOMP_FULLSCREEN").is_some_and(|value| value == "1");
            let flags = WINDOW_RESIZABLE | WINDOW_HIGH_PIXEL_DENSITY | if fullscreen { WINDOW_FULLSCREEN } else { 0 };
            if choice != "cpu" {
                let set_attribute: unsafe extern "C" fn(c_int, c_int) -> bool = symbol(library, "SDL_GL_SetAttribute");
                let destroy_window: unsafe extern "C" fn(Pointer) = symbol(library, "SDL_DestroyWindow");
                // Cocoa's newer profiles lack the fixed-function calls the game
                // uses, so macOS gets 2.1 with no profile.
                let (major, minor, profile) = if cfg!(target_os = "macos") { (2, 1, 0) } else { (3, 3, GL_CONTEXT_PROFILE_COMPATIBILITY) };
                set_attribute(GL_CONTEXT_MAJOR_VERSION, major);
                set_attribute(GL_CONTEXT_MINOR_VERSION, minor);
                set_attribute(GL_CONTEXT_PROFILE_MASK, profile);
                set_attribute(GL_DEPTH_SIZE, 24);
                set_attribute(GL_STENCIL_SIZE, 8);
                window = create_window(name.as_ptr(), WIDTH * WINDOW_SCALE, HEIGHT * WINDOW_SCALE, flags | WINDOW_OPENGL);
                if !window.is_null() {
                    // The game has no other renderer, so software OpenGL will do.
                    let _ = choice;
                    screen = GlScreen::open(library, window, true);
                    if screen.is_none() {
                        destroy_window(window);
                        window = std::ptr::null_mut();
                    }
                }
            }
            if window.is_null() {
                window = create_window(name.as_ptr(), WIDTH * WINDOW_SCALE, HEIGHT * WINDOW_SCALE, flags);
            }
            if window.is_null() {
                return None;
            }
            if icon.len() == ICON_SIZE as usize * ICON_SIZE as usize * 4 {
                let create_surface: unsafe extern "C" fn(c_int, c_int, u32, *const u8, c_int) -> Pointer = symbol(library, "SDL_CreateSurfaceFrom");
                let set_icon: unsafe extern "C" fn(Pointer, Pointer) -> bool = symbol(library, "SDL_SetWindowIcon");
                let surface = create_surface(ICON_SIZE, ICON_SIZE, PIXELFORMAT_RGBA32, icon.as_ptr(), ICON_SIZE * 4);
                if !surface.is_null() {
                    set_icon(window, surface);
                }
            }
            // Frames are shown at a refresh, so none is torn, and each stays
            // on screen for whole refreshes. `ddraw::wait_for_refresh` paces them.
            let (gl, renderer, texture, vsync) = match screen {
                Some((screen, renderer, vsync)) => (Some(screen), renderer, std::ptr::null_mut(), vsync),
                None => {
                    let renderer = create_renderer(window, std::ptr::null());
                    if renderer.is_null() {
                        return None;
                    }
                    let set_vsync: unsafe extern "C" fn(Pointer, c_int) -> bool = symbol(library, "SDL_SetRenderVSync");
                    let vsync = std::env::var_os("RECOMP_NO_VSYNC").is_none() && set_vsync(renderer, 1);
                    set_logical(renderer, WIDTH, HEIGHT, LOGICAL_LETTERBOX);
                    let texture = create_texture(renderer, PIXELFORMAT_RGB565, TEXTUREACCESS_STREAMING, WIDTH, HEIGHT);
                    (None, renderer, texture, vsync)
                }
            };
            hide_cursor();
            let set_fullscreen: unsafe extern "C" fn(Pointer, bool) -> bool = symbol(library, "SDL_SetWindowFullscreen");
            if fullscreen {
                // Wait until the system has made it so.
                let sync: unsafe extern "C" fn(Pointer) -> bool = symbol(library, "SDL_SyncWindow");
                sync(window);
            }
            let mut video = Video {
                window,
                renderer,
                texture,
                gl,
                last_present: Instant::now(),
                shown_frame: None,
                stats: false,
                note: None,
                frame_times: VecDeque::with_capacity(recomp_hud::FRAMES),
                hud: recomp_hud::Hud::load(library, sys::symbol),
                fullscreen,
                vsync,
                set_swap_interval: symbol(library, "SDL_GL_SetSwapInterval"),
                set_render_vsync: symbol(library, "SDL_SetRenderVSync"),
                display_for_window: symbol(library, "SDL_GetDisplayForWindow"),
                display_mode: symbol(library, "SDL_GetCurrentDisplayMode"),
                buttons: 0,
                relative: false,
                remainder: (0.0, 0.0),
                wheel: 0.0,
                set_relative: symbol(library, "SDL_SetWindowRelativeMouseMode"),
                to_window: symbol(library, "SDL_RenderCoordinatesToWindow"),
                warp_mouse: symbol(library, "SDL_WarpMouseInWindow"),
                create_texture,
                update_texture: symbol(library, "SDL_UpdateTexture"),
                render_clear: symbol(library, "SDL_RenderClear"),
                render_texture: symbol(library, "SDL_RenderTexture"),
                set_texture_blend: symbol(library, "SDL_SetTextureBlendMode"),
                destroy_texture: symbol(library, "SDL_DestroyTexture"),
                render_present: symbol(library, "SDL_RenderPresent"),
                poll_event: symbol(library, "SDL_PollEvent"),
                convert_coordinates: symbol(library, "SDL_ConvertEventToRenderCoordinates"),
                set_fullscreen,
                key_from_scancode: symbol(library, "SDL_GetKeyFromScancode"),
                open_gamepad: symbol(library, "SDL_OpenGamepad"),
                set_blend: symbol(library, "SDL_SetRenderDrawBlendMode"),
                set_color: symbol(library, "SDL_SetRenderDrawColor"),
                fill_rect: symbol(library, "SDL_RenderFillRect"),
                draw_line: symbol(library, "SDL_RenderLine"),
                debug_text: symbol(library, "SDL_RenderDebugText"),
                set_scale: symbol(library, "SDL_SetRenderScale"),
                show_cursor: symbol(library, "SDL_ShowCursor"),
                hide_cursor: symbol(library, "SDL_HideCursor"),
                set_window_size: symbol(library, "SDL_SetWindowSize"),
                pixel_density: symbol(library, "SDL_GetWindowPixelDensity"),
            };
            if let Some(screen) = video.gl.as_ref() {
                let (mut units, mut pixels) = ((0, 0), (0, 0));
                (screen.size)(window, &mut units.0, &mut units.1);
                (screen.size_in_pixels)(window, &mut pixels.0, &mut pixels.1);
                crate::runlog::line(&format!("window: {}x{}, {}x{} pixels", units.0, units.1, pixels.0, pixels.1));
            }
            if fullscreen {
                // With OpenGL on Wayland the buffer being drawn to can still have the size the
                // window was made with while the window already reports the screen's: the next
                // swap brings the new one. A first picture shown with that buffer is placed for
                // the screen in the old size and stretched (Incubation's opening logo; user,
                // 2026-12-04). So two black pictures go first.
                for _ in 0..2 {
                    video.present_gl(Picture::Last, false);
                }
            }
            Some(video)
        }
    }
}

/// Frame rate and a graph of recent frames, over the picture: each column is a
/// frame, as tall as it took. The lines mark 60 and 30 frames a second.
/// The start of SDL_DisplayMode, up to the refresh rate.
#[repr(C)]
pub struct DisplayMode {
    display: u32,
    format: u32,
    width: c_int,
    height: c_int,
    pixel_density: f32,
    refresh_rate: f32,
}

impl Video {
    /// How long the display's refresh takes, where the window is now.
    pub fn refresh(&self) -> Duration {
        const SLOWEST: f32 = 24.0;
        let mode = unsafe { (self.display_mode)((self.display_for_window)(self.window)) };
        match unsafe { mode.as_ref() } {
            Some(mode) if mode.refresh_rate >= SLOWEST => Duration::from_secs_f32(1.0 / mode.refresh_rate),
            _ => DEFAULT_REFRESH,
        }
    }

    pub fn vsync(&self) -> bool {
        self.vsync
    }

    /// Turns waiting for the display's refresh on or off while the game runs.
    /// Returns whether it's on now: a driver can refuse either.
    fn set_vsync(&mut self, wanted: bool) -> bool {
        let done = unsafe {
            match self.gl {
                Some(_) => (self.set_swap_interval)(wanted as c_int),
                None => (self.set_render_vsync)(self.renderer, wanted as c_int),
            }
        };
        if done {
            self.vsync = wanted;
        }
        self.vsync
    }

    /// OpenGL, when the window is drawn with it.
    pub fn gl(&self) -> Option<&'static Gl> {
        self.gl.as_ref().map(|screen| screen.gl)
    }

    /// Turns a mouse event's window position into the game's.
    fn convert(&self, event: &mut Event) {
        let Some(screen) = self.gl.as_ref() else {
            unsafe { (self.convert_coordinates)(self.renderer, event) };
            return;
        };
        let kind = event.u32_at(0);
        if !matches!(kind, EVENT_MOUSE_MOTION | EVENT_MOUSE_BUTTON_DOWN | EVENT_MOUSE_BUTTON_UP) {
            return;
        }
        let (x, y, width, height) = screen.area(self.window, false);
        let (across, down) = (WIDTH as f32 / width as f32, HEIGHT as f32 / height as f32);
        event.set_f32(28, (event.f32_at(28) - x as f32) * across);
        event.set_f32(32, (event.f32_at(32) - y as f32) * down);
        if kind == EVENT_MOUSE_MOTION {
            event.set_f32(36, event.f32_at(36) * across);
            event.set_f32(40, event.f32_at(40) * down);
        }
    }

    /// Where a game position is in the window.
    fn game_to_window(&self, x: f32, y: f32) -> (f32, f32) {
        let Some(screen) = self.gl.as_ref() else {
            let (mut window_x, mut window_y) = (0.0, 0.0);
            unsafe { (self.to_window)(self.renderer, x, y, &mut window_x, &mut window_y) };
            return (window_x, window_y);
        };
        let (left, top, width, height) = screen.area(self.window, false);
        (left as f32 + x * width as f32 / WIDTH as f32, top as f32 + y * height as f32 / HEIGHT as f32)
    }

    /// Empties the surface that goes over the picture, for new drawing.
    fn clear_overlay(&self) {
        unsafe {
            (self.set_color)(self.renderer, 0, 0, 0, 0);
            (self.render_clear)(self.renderer);
        }
    }

    /// Puts a picture in the window with OpenGL, as large as fits, and over
    /// it what was drawn to the surface since `clear_overlay`.
    fn present_gl(&mut self, picture: Picture, overlay: bool) {
        self.draw_gl(picture, overlay);
        if let Some(screen) = self.gl.as_mut() {
            unsafe { screen.swap_window(self.window) };
        }
    }

    /// What the window shows, as RGB with the top row first, for a script's
    /// `window` step. Only with OpenGL: it's drawn again and read back.
    pub fn window_picture(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        let overlay = self.gl.as_ref()?.overlay_shown;
        let game_frame = self.gl.as_ref()?.target.is_some();
        if game_frame {
            // A game drawing with OpenGL itself: its frame and the overlay,
            // as the last swap showed them.
            if let Some((renderer, scale)) = (self.stats || self.note_showing()).then(|| self.hud_for_gl()).flatten() {
                self.draw_hud(renderer, scale);
            }
        } else {
            self.draw_gl(Picture::Last, overlay);
        }
        let hud_drawn = self.stats || self.note_showing();
        let gl = self.gl.as_ref()?.gl;
        if let Some(target) = self.gl.as_mut()?.target.as_mut() {
            unsafe { target.resolve(gl) };
        }
        let screen = self.gl.as_ref()?;
        let (mut width, mut height) = (0, 0);
        let mut pixels;
        unsafe {
            (screen.size_in_pixels)(self.window, &mut width, &mut height);
            if let Some(target) = screen.target.as_ref() {
                let drawn = hud_drawn.then(|| self.hud.as_ref().and_then(|hud| screen.hud_pixels(hud))).flatten();
                target.present(screen.gl, (width, height), drawn);
            }
            pixels = vec![0u8; (width * height * 3) as usize];
            (screen.gl.pixel_store)(gl::PACK_ALIGNMENT, 1);
            (screen.gl.read_pixels)(0, 0, width, height, gl::RGB, gl::UNSIGNED_BYTE, pixels.as_mut_ptr() as *mut c_void);
        }
        if let Some(target) = self.gl.as_mut()?.target.as_mut() {
            unsafe { target.bind(gl) };
        }
        // The window's rows come bottom first.
        let rows: Vec<u8> = pixels.chunks((width * 3) as usize).rev().flatten().copied().collect();
        Some((width as u32, height as u32, rows))
    }

    /// Draws into the window's back buffer, and leaves the window's frame
    /// buffer bound (`GlScreen::swap_window` binds the game's again).
    fn draw_gl(&mut self, picture: Picture, overlay: bool) {
        let Some(screen) = self.gl.as_mut() else { return };
        let gl = screen.gl;
        screen.overlay_shown = overlay;
        unsafe {
            match picture {
                Picture::Texture(texture) => screen.shown = texture,
                Picture::Pixels(pixels, width, height, format, kind) => {
                    (gl.bind_texture)(gl::TEXTURE_2D, screen.frame);
                    (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGB8 as i32, width, height, 0, format, kind, pixels);
                    screen.shown = screen.frame;
                }
                Picture::Last => {}
            }
            let (mut width, mut height) = (0, 0);
            (screen.size_in_pixels)(self.window, &mut width, &mut height);
            let window_height = height;
            (gl.bind_framebuffer)(gl::FRAMEBUFFER, 0);
            (gl.viewport)(0, 0, width, height);
            (gl.disable)(gl::SCISSOR_TEST);
            (gl.disable)(gl::BLEND);
            (gl.color_mask)(1, 1, 1, 1);
            (gl.clear_color)(0.0, 0.0, 0.0, 1.0);
            (gl.clear)(gl::COLOR_BUFFER_BIT);
            let (x, y, width, height) = screen.area(self.window, true);
            (gl.viewport)(x, y, width, height);
            if screen.shown != 0 {
                screen.cover.draw(gl, screen.shown, true, false);
            }
            if overlay {
                (screen.flush)(self.renderer);
                let pixels = *((screen.surface as *const u8).add(SURFACE_PIXELS) as *const *const c_void);
                (gl.bind_texture)(gl::TEXTURE_2D, screen.overlay);
                (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, WIDTH, HEIGHT, 0, gl::RGBA, gl::UNSIGNED_BYTE, pixels);
                // SDL blended onto nothing, so the colours are already
                // multiplied by their alpha.
                (gl.enable)(gl::BLEND);
                (gl.blend_func)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
                screen.cover.draw(gl, screen.overlay, true, false);
                (gl.disable)(gl::BLEND);
            }
            if let Some(pixels) = self.hud.as_ref().filter(|_| screen.hud_shown).and_then(|hud| hud.pixels()) {
                // Its own corner of the window, at the window's resolution.
                (gl.viewport)(0, window_height - pixels.height, pixels.width, pixels.height);
                (gl.bind_texture)(gl::TEXTURE_2D, screen.hud_texture);
                (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, pixels.width, pixels.height, 0, gl::RGBA, gl::UNSIGNED_BYTE, pixels.data);
                (gl.enable)(gl::BLEND);
                (gl.blend_func)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
                screen.cover.draw(gl, screen.hud_texture, true, false);
                (gl.disable)(gl::BLEND);
            }
        }
    }

    /// When the last frame was put on screen.
    pub fn last_present(&self) -> Instant {
        self.last_present
    }

    pub fn record_frame(&mut self, milliseconds: f32) {
        recomp_hud::record_frame(&mut self.frame_times, milliseconds);
    }

    /// Shows a line for `NOTE_TIME`, as `host::show_note` asks.
    pub fn show_note(&mut self, text: &str) {
        self.note = Some((text.to_string(), Instant::now()));
    }

    /// Whether a note is still to be shown.
    fn note_showing(&self) -> bool {
        self.note.as_ref().is_some_and(|(_, since)| since.elapsed() < NOTE_TIME)
    }

    /// Draws the frame counter, when it's on, and the note, on `renderer`
    /// with `scale` pixels to a unit.
    fn draw_hud(&self, renderer: Pointer, scale: f32) {
        let Some(hud) = self.hud.as_ref() else { return };
        let note = self.note.as_ref().filter(|_| self.note_showing()).map(|(text, _)| text.as_str());
        hud.draw(renderer, scale, self.stats.then_some(&self.frame_times), note);
    }

    /// Makes the overlay's surface for this window's height and empties it,
    /// and gives its renderer and the pixels a unit. None without OpenGL (the
    /// window's own renderer draws the overlay then, a unit a pixel of the
    /// game's 640x480 picture) or if SDL won't make it.
    fn hud_for_gl(&mut self) -> Option<(Pointer, f32)> {
        let screen = self.gl.as_ref()?;
        let (mut width, mut height) = (0, 0);
        unsafe { (screen.size_in_pixels)(self.window, &mut width, &mut height) };
        let fit = self.hud.as_mut()?.fit(height)?;
        if fit.made {
            crate::runlog::line(&format!("overlay drawn at the window's resolution: {} pixels a unit, window {width}x{height}", fit.scale));
        }
        self.hud.as_ref()?.clear(fit.renderer);
        Some((fit.renderer, fit.scale))
    }
}

/// The game's `SetCursorPos`. Games that scroll or turn on a drag put the cursor
/// back each frame and read how far it went. Only the game's pointer moves, so
/// the next mouse event would report the real cursor, still far away, and the
/// view would jump. While a button is held, the pointer follows the mouse's
/// movement instead.
pub fn set_cursor(cpu: &mut Cpu, x: u32, y: u32) {
    cpu.host.pointer = (x.min(639), y.min(479));
    if let Some(video) = cpu.host.video.as_mut() {
        if video.buttons != 0 && !video.relative {
            video.relative = true;
            video.remainder = (0.0, 0.0);
            unsafe { (video.set_relative)(video.window, true) };
        }
    }
}

/// Shows or hides the frame counter.
pub fn toggle_stats(cpu: &mut Cpu) {
    if let Some(video) = cpu.host.video.as_mut() {
        video.stats = !video.stats;
    }
}

/// The frame buffer a game that draws with OpenGL itself (`opengl.rs`) draws
/// to, at the size it asked for. Each frame it goes to the window as large as
/// fits, through the game's hardware gamma ramp, so the window can be any
/// size (fullscreen too) and the display's own gamma is left alone.
struct GameTarget {
    framebuffer: u32,
    color: u32,
    depth: u32,
    width: i32,
    height: i32,
    program: u32,
    turn: i32,
    picture: i32,
    ramp_uniform: i32,
    /// 256x1: the game's `SetDeviceGammaRamp`, as red, green and blue.
    ramp: u32,
    array: u32,
    /// The part of the frame to fit into the window in a 4:3 area (a menu's,
    /// `opengl::menu_area`; from the bottom left). None shows it all.
    menu: Option<(i32, i32, i32, i32)>,
    /// Anti-aliasing (`recomp_msaa`): the game draws into this multisampled copy, with its own
    /// depth and stencil, which is resolved into `color` before anything reads the frame.
    samples: recomp_msaa::Multisampled,
    /// Samples per pixel, as the card allows: 1 is off.
    level: i32,
}

/// The viewport the whole frame is drawn with: letterboxed, or, for a menu's
/// frame, so that `menu` lands in the window's largest 4:3 area. What is
/// around it in the frame then falls beside that area or outside the window.
fn frame_viewport(window: (i32, i32), frame: (i32, i32), menu: Option<(i32, i32, i32, i32)>) -> (i32, i32, i32, i32) {
    let Some((x, y, width, height)) = menu else { return gl::letterbox(window, frame) };
    let (left, bottom, wide, high) = gl::letterbox(window, (WIDTH, HEIGHT));
    let (across, up) = (wide as f64 / width as f64, high as f64 / height as f64);
    let round = |value: f64| value.round() as i32;
    (
        round(left as f64 - x as f64 * across),
        round(bottom as f64 - y as f64 * up),
        round(frame.0 as f64 * across),
        round(frame.1 as f64 * up),
    )
}

#[cfg(test)]
#[test]
fn a_menu_fits_the_window_whatever_the_frames_shape() {
    // The Steam Deck (1280x800) with a 16:9, a 21:9 and a 16:10 frame: the
    // menu's area is always 1066x800 at (107, 0).
    for (frame, menu) in [((1920, 1080), (240, 0, 1440, 1080)), ((3440, 1440), (760, 0, 1920, 1440)), ((1680, 1050), (140, 0, 1400, 1050))] {
        let (x, y, width, height) = frame_viewport((1280, 800), frame, Some(menu));
        let at = |from: i32, size: i32, part: i32, whole: i32| from + (part as i64 * size as i64 / whole as i64) as i32;
        assert!((at(x, width, menu.0, frame.0) - 107).abs() <= 1, "{frame:?}");
        assert!((at(x, width, menu.0 + menu.2, frame.0) - 1173).abs() <= 1, "{frame:?}");
        assert_eq!((y, height), (0, 800), "{frame:?}");
    }
    // A 5:4 screen is narrower than the menu: bars above and below only.
    assert_eq!(frame_viewport((1280, 1024), (1920, 1080), Some((240, 0, 1440, 1080))), (-213, 32, 1707, 960));
    // Play keeps the frame's own shape.
    assert_eq!(frame_viewport((1280, 800), (1920, 1080), None), (0, 40, 1280, 720));
}

/// Looks each colour up in the gamma ramp, at texel centres.
#[cfg(not(target_os = "macos"))]
const GAMMA_FRAGMENT: &str = "#version 330 core
uniform sampler2D u_picture;
uniform sampler2D u_ramp;
in vec2 v_at;
out vec4 o_color;
float look(float value, int channel) {
    return texture(u_ramp, vec2(value * (255.0 / 256.0) + 0.5 / 256.0, 0.5))[channel];
}
void main() {
    vec3 c = texture(u_picture, v_at).rgb;
    o_color = vec4(look(c.r, 0), look(c.g, 1), look(c.b, 2), 1.0);
}
";

/// The same in GLSL 1.20, for macOS's legacy context.
#[cfg(target_os = "macos")]
const GAMMA_FRAGMENT: &str = "#version 120
uniform sampler2D u_picture;
uniform sampler2D u_ramp;
varying vec2 v_at;
float ramp_at(float value) {
    return value * (255.0 / 256.0) + 0.5 / 256.0;
}
void main() {
    vec3 c = texture2D(u_picture, v_at).rgb;
    gl_FragColor = vec4(
        texture2D(u_ramp, vec2(ramp_at(c.r), 0.5)).r,
        texture2D(u_ramp, vec2(ramp_at(c.g), 0.5)).g,
        texture2D(u_ramp, vec2(ramp_at(c.b), 0.5)).b,
        1.0);
}
";

const RGB16: i32 = 0x8054;
const UNSIGNED_SHORT: u32 = 0x1403;
const CULL_FACE: u32 = 0x0b44;
const ALPHA_TEST: u32 = 0x0bc0;
const STENCIL_TEST: u32 = 0x0b90;

/// The ramp that leaves colours as they are, as Win32 lays it out.
pub fn identity_ramp() -> Vec<u16> {
    (0..3).flat_map(|_| (0..256u32).map(|value| (value * 257) as u16)).collect()
}

/// A Win32 ramp (all red, then green, then blue) as RGB texels.
fn interleave(ramp: &[u16]) -> Vec<u16> {
    (0..256).flat_map(|at| [ramp[at], ramp[256 + at], ramp[512 + at]]).collect()
}

impl GameTarget {
    /// `array` is the `Cover`'s vertex array, which the gamma pass draws with.
    /// `level` is the anti-aliasing (`GameTarget::level`).
    unsafe fn new(gl: &Gl, array: u32, width: i32, height: i32, level: i32) -> Option<GameTarget> {
        let program = match gl::cover_program(gl, GAMMA_FRAGMENT) {
            Ok(program) => program,
            Err(problem) => {
                println!("no gamma program, so the game draws to the window: {problem}");
                return None;
            }
        };
        let color = gl.texture(gl::LINEAR);
        (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, width, height, 0, gl::RGBA, gl::UNSIGNED_BYTE, std::ptr::null());
        let mut depth = 0;
        (gl.gen_renderbuffers)(1, &mut depth);
        (gl.bind_renderbuffer)(gl::RENDERBUFFER, depth);
        (gl.renderbuffer_storage)(gl::RENDERBUFFER, gl::DEPTH24_STENCIL8, width, height);
        (gl.bind_renderbuffer)(gl::RENDERBUFFER, 0);
        let mut framebuffer = 0;
        (gl.gen_framebuffers)(1, &mut framebuffer);
        (gl.bind_framebuffer)(gl::FRAMEBUFFER, framebuffer);
        (gl.framebuffer_texture)(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, color, 0);
        (gl.framebuffer_renderbuffer)(gl::FRAMEBUFFER, gl::DEPTH_STENCIL_ATTACHMENT, gl::RENDERBUFFER, depth);
        let ramp = gl.texture(gl::LINEAR);
        (gl.pixel_store)(gl::UNPACK_ALIGNMENT, 2);
        (gl.tex_image)(gl::TEXTURE_2D, 0, RGB16, 256, 1, 0, gl::RGB, UNSIGNED_SHORT, interleave(&identity_ramp()).as_ptr() as *const c_void);
        (gl.pixel_store)(gl::UNPACK_ALIGNMENT, 4);
        (gl.bind_texture)(gl::TEXTURE_2D, 0);
        let target = GameTarget {
            framebuffer,
            color,
            depth,
            width,
            height,
            program,
            turn: gl.uniform(program, c"u_turn"),
            picture: gl.uniform(program, c"u_picture"),
            ramp_uniform: gl.uniform(program, c"u_ramp"),
            ramp,
            array,
            menu: None,
            samples: recomp_msaa::Multisampled::new(),
            level,
        };
        if (gl.check_framebuffer)(gl::FRAMEBUFFER) != gl::FRAMEBUFFER_COMPLETE {
            println!("no {width}x{height} frame buffer, so the game draws to the window");
            target.delete(gl);
            return None;
        }
        Some(target)
    }

    /// The anti-aliasing samples' shape for this frame.
    fn shape(&self) -> recomp_msaa::Shape {
        // The game clears its depth to 1, as OpenGL does by default.
        recomp_msaa::Shape { width: self.width, height: self.height, count: self.level, far: 1.0 }
    }

    /// Binds the frame buffer the game draws into: the samples when anti-aliasing is on (made
    /// at the first bind), else the frame itself. The game's OpenGL state is kept, since the
    /// crate sets its own while it makes the samples.
    unsafe fn bind(&mut self, gl: &Gl) {
        let mut framebuffer = self.framebuffer;
        if let Some(card) = recomp_msaa::card().filter(|_| self.level > 1) {
            (gl.push_attrib)(gl::ALL_ATTRIB_BITS);
            let shape = self.shape();
            framebuffer = self.samples.drawing(&recomp_msaa::WithStencil(card), shape, self.framebuffer, None).framebuffer;
            (gl.pop_attrib)();
        }
        (gl.bind_framebuffer)(gl::FRAMEBUFFER, framebuffer);
    }

    /// Brings `color` up to the samples' picture before something reads the frame, and binds
    /// the frame itself, where the reading happens; `bind` goes back to the samples after.
    unsafe fn resolve(&mut self, gl: &Gl) {
        if let Some(card) = recomp_msaa::card() {
            // The blit takes the scissor and colour mask off: the game's own come back.
            (gl.push_attrib)(gl::ALL_ATTRIB_BITS);
            self.samples.resolve(&recomp_msaa::WithStencil(card), self.framebuffer, self.width, self.height);
            (gl.pop_attrib)();
        }
        (gl.bind_framebuffer)(gl::FRAMEBUFFER, self.framebuffer);
    }

    /// Says in the log how the frame is drawn now, after a `bind`: true when it's as asked
    /// (multisampled, or plainly with anti-aliasing off).
    fn log_anti_aliasing(&self) -> bool {
        let most = recomp_msaa::card().map_or(1, |card| card.most());
        let drawn = self.level <= 1 || self.samples.multisampled();
        let how = if self.level <= 1 {
            "off".to_string()
        } else if drawn {
            format!("{}x", self.level)
        } else {
            format!("{}x asked, but the samples couldn't be made, so it's drawn plainly", self.level)
        };
        crate::runlog::line(&format!("anti-aliasing: {how} ({}x{} frame, the graphics card offers {most}x)", self.width, self.height));
        drawn
    }

    /// Changes the anti-aliasing level: the frame keeps its picture, and the next bind makes new
    /// samples. The frame itself stays bound.
    unsafe fn set_level(&mut self, gl: &Gl, level: i32) {
        if let Some(card) = recomp_msaa::card() {
            (gl.push_attrib)(gl::ALL_ATTRIB_BITS);
            self.samples.clear(&recomp_msaa::WithStencil(card), self.framebuffer, self.width, self.height);
            (gl.pop_attrib)();
        }
        self.level = level;
        (gl.bind_framebuffer)(gl::FRAMEBUFFER, self.framebuffer);
    }

    unsafe fn delete(mut self, gl: &Gl) {
        self.set_level(gl, 1);
        (gl.bind_framebuffer)(gl::FRAMEBUFFER, 0);
        (gl.delete_framebuffers)(1, &self.framebuffer);
        (gl.delete_renderbuffers)(1, &self.depth);
        (gl.delete_textures)(1, &self.color);
        (gl.delete_textures)(1, &self.ramp);
    }

    /// Draws the game's frame into the window's back buffer, placed by
    /// `frame_viewport`, and over it the runtime's overlay (notes, the frame
    /// counter) when there is one: its texture, the 640x480 surface's pixels,
    /// and the cover that draws it. Leaves the game's OpenGL state as it was,
    /// except that the window's frame buffer stays bound: the caller binds the
    /// game's again after swapping or reading the window.
    unsafe fn present(&self, gl: &Gl, window: (i32, i32), overlay: Option<(&Cover, u32, *const c_void, (c_int, c_int))>) {
        let mut saved = [0i32; 4];
        for (value, name) in saved.iter_mut().zip([gl::CURRENT_PROGRAM, gl::VERTEX_ARRAY_BINDING, gl::ACTIVE_TEXTURE, gl::ARRAY_BUFFER_BINDING]) {
            (gl.get_integer)(name, value);
        }
        (gl.push_attrib)(gl::ALL_ATTRIB_BITS);
        let mut bound = [0i32; 2];
        (gl.active_texture)(gl::TEXTURE1);
        (gl.get_integer)(gl::TEXTURE_BINDING_2D, &mut bound[1]);
        (gl.bind_texture)(gl::TEXTURE_2D, self.ramp);
        (gl.active_texture)(gl::TEXTURE0);
        (gl.get_integer)(gl::TEXTURE_BINDING_2D, &mut bound[0]);
        (gl.bind_texture)(gl::TEXTURE_2D, self.color);
        (gl.bind_framebuffer)(gl::FRAMEBUFFER, 0);
        for state in [gl::SCISSOR_TEST, gl::BLEND, gl::DEPTH_TEST, CULL_FACE, ALPHA_TEST, STENCIL_TEST] {
            (gl.disable)(state);
        }
        (gl.color_mask)(1, 1, 1, 1);
        (gl.depth_mask)(0);
        (gl.viewport)(0, 0, window.0, window.1);
        (gl.clear_color)(0.0, 0.0, 0.0, 1.0);
        (gl.clear)(gl::COLOR_BUFFER_BIT);
        let (x, y, width, height) = frame_viewport(window, (self.width, self.height), self.menu);
        (gl.viewport)(x, y, width, height);
        (gl.use_program)(self.program);
        (gl.uniform_1i)(self.turn, 0);
        (gl.uniform_1i)(self.picture, 0);
        (gl.uniform_1i)(self.ramp_uniform, 1);
        (gl.bind_vertex_array)(self.array);
        (gl.draw_arrays)(gl::TRIANGLES, 0, 3);
        if let Some((cover, texture, pixels, (width, height))) = overlay {
            // The overlay's own surface, at the window's resolution, in the
            // window's top left corner.
            (gl.viewport)(0, window.1 - height, width, height);
            (gl.bind_texture)(gl::TEXTURE_2D, texture);
            (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, width, height, 0, gl::RGBA, gl::UNSIGNED_BYTE, pixels);
            // SDL blended onto nothing, so the colours are already multiplied
            // by their alpha.
            (gl.enable)(gl::BLEND);
            (gl.blend_func)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
            cover.draw(gl, texture, true, false);
        }
        (gl.bind_vertex_array)(saved[1] as u32);
        (gl.use_program)(saved[0] as u32);
        (gl.bind_buffer)(gl::ARRAY_BUFFER, saved[3] as u32);
        (gl.bind_texture)(gl::TEXTURE_2D, bound[0] as u32);
        (gl.active_texture)(gl::TEXTURE1);
        (gl.bind_texture)(gl::TEXTURE_2D, bound[1] as u32);
        (gl.active_texture)(saved[2] as u32);
        (gl.pop_attrib)();
    }

    unsafe fn set_ramp(&self, gl: &Gl, ramp: &[u16]) {
        let mut bound = 0;
        (gl.get_integer)(gl::TEXTURE_BINDING_2D, &mut bound);
        (gl.bind_texture)(gl::TEXTURE_2D, self.ramp);
        (gl.pixel_store)(gl::UNPACK_ALIGNMENT, 2);
        (gl.tex_sub_image)(gl::TEXTURE_2D, 0, 0, 0, 256, 1, gl::RGB, UNSIGNED_SHORT, interleave(ramp).as_ptr() as *const c_void);
        (gl.pixel_store)(gl::UNPACK_ALIGNMENT, 4);
        (gl.bind_texture)(gl::TEXTURE_2D, bound as u32);
    }
}

/// For a game that draws with OpenGL itself (`opengl.rs`).
impl Video {
    /// SDL_GL_GetProcAddress, when the window has OpenGL.
    pub fn gl_address(&self) -> Option<unsafe extern "C" fn(*const c_char) -> *mut c_void> {
        self.gl.as_ref().map(|screen| screen.address)
    }

    /// The size of the game's frame buffer.
    pub fn drawable_size(&self) -> (i32, i32) {
        let Some(screen) = self.gl.as_ref() else { return (WIDTH, HEIGHT) };
        if let Some(target) = screen.target.as_ref() {
            return (target.width, target.height);
        }
        let (mut width, mut height) = (0, 0);
        unsafe { (screen.size_in_pixels)(self.window, &mut width, &mut height) };
        (width, height)
    }

    /// Whether the game draws to its own frame buffer, so that its
    /// `glDrawBuffer(GL_BACK)` means that buffer's colour.
    pub fn has_game_target(&self) -> bool {
        self.gl.as_ref().is_some_and(|screen| screen.target.is_some())
    }

    /// The game's `SetDeviceGammaRamp`: 3x256 values, red first. False
    /// when there's nowhere to apply it.
    pub fn set_gamma_ramp(&mut self, ramp: &[u16]) -> bool {
        let Some(screen) = self.gl.as_ref() else { return false };
        let Some(target) = screen.target.as_ref() else { return false };
        if ramp.len() < 768 {
            return false;
        }
        unsafe { target.set_ramp(screen.gl, ramp) };
        true
    }

    /// What the game drew this frame, read from the back buffer before the
    /// swap: RGB, top row first.
    pub fn game_frame(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        let (width, height) = self.drawable_size();
        let mut pixels = vec![0u8; (width * height * 3) as usize];
        self.reading_frame(|gl| unsafe {
            (gl.pixel_store)(gl::PACK_ALIGNMENT, 1);
            (gl.read_pixels)(0, 0, width, height, gl::RGB, gl::UNSIGNED_BYTE, pixels.as_mut_ptr() as *mut c_void);
            (gl.pixel_store)(gl::PACK_ALIGNMENT, 4); // OpenGL's default, which the game expects.
        })?;
        let rows: Vec<u8> = pixels.chunks((width * 3) as usize).rev().flatten().copied().collect();
        Some((width as u32, height as u32, rows))
    }

    /// Runs `read` on the game's frame as it is now, with anti-aliasing's samples resolved into
    /// it first: the game's own `glReadPixels` and `glCopyTex*Image2D` (`opengl::from_frame`)
    /// and a script's pictures. None without OpenGL.
    pub fn reading_frame<T>(&mut self, read: impl FnOnce(&Gl) -> T) -> Option<T> {
        let screen = self.gl.as_mut()?;
        let gl = screen.gl;
        let Some(target) = screen.target.as_mut() else { return Some(read(gl)) };
        unsafe {
            target.resolve(gl);
            let result = read(gl);
            target.bind(gl);
            Some(result)
        }
    }

    /// The anti-aliasing level the game's frame is drawn with now (1 is off), and the most the
    /// graphics card offers (1 when none, or without OpenGL).
    pub fn anti_aliasing(&self) -> (i32, i32) {
        let level = self.gl.as_ref().and_then(|screen| screen.target.as_ref()).map_or(1, |target| target.level);
        (level, recomp_msaa::card().map_or(1, |card| card.most()))
    }

    /// Draws the game's frame with `level` samples per pixel from the next frame on (capped at
    /// what the card offers); what it shows now stays. False when the samples couldn't be made,
    /// so the frame is drawn plainly.
    pub fn set_anti_aliasing(&mut self, level: i32) -> bool {
        let Some(screen) = self.gl.as_mut() else { return level <= 1 };
        let gl = screen.gl;
        let level = recomp_msaa::card().map_or(1, |card| card.level(level));
        let Some(target) = screen.target.as_mut() else { return level <= 1 };
        unsafe {
            target.set_level(gl, level);
            target.bind(gl);
        }
        target.log_anti_aliasing()
    }

    /// Shows the frame the game drew; `menu` as `GameTarget::menu`.
    pub fn swap_game_frame(&mut self, menu: Option<(i32, i32, i32, i32)>) {
        if let Some(screen) = self.gl.as_mut() {
            let gl = screen.gl;
            if let Some(target) = screen.target.as_mut() {
                target.menu = menu;
                unsafe { target.resolve(gl) };
            }
        }
        let hud = (self.stats || self.note_showing()).then(|| self.hud_for_gl()).flatten();
        if let Some((renderer, scale)) = hud {
            self.draw_hud(renderer, scale);
        }
        if let Some(screen) = self.gl.as_ref() {
            if let Some(target) = screen.target.as_ref() {
                let (mut width, mut height) = (0, 0);
                unsafe {
                    (screen.size_in_pixels)(self.window, &mut width, &mut height);
                    let drawn = hud.and_then(|_| self.hud.as_ref().and_then(|hud| screen.hud_pixels(hud)));
                    target.present(screen.gl, (width, height), drawn);
                }
            }
        }
        if let Some(screen) = self.gl.as_mut() {
            unsafe { screen.swap_window(self.window) };
        }
        let now = Instant::now();
        let since = (now - self.last_present).as_secs_f32() * 1000.0;
        self.record_frame(since);
        self.last_present = now;
    }

    /// Makes the frame buffer the game draws to the size it asks for when it
    /// creates its window, and the window that size unless fullscreen.
    pub fn set_game_size(&mut self, width: i32, height: i32) {
        if width <= 0 || height <= 0 {
            return;
        }
        if let Some(screen) = self.gl.as_mut() {
            let same = screen.target.as_ref().is_some_and(|target| (target.width, target.height) == (width, height));
            if !same {
                unsafe {
                    // A new size keeps the level; the first frame takes the launcher's (or
                    // `--msaa`), as far as the card goes.
                    let level = match screen.target.take() {
                        Some(old) => {
                            let level = old.level;
                            old.delete(screen.gl);
                            level
                        }
                        None => recomp_msaa::card().map_or(1, |card| card.level(recomp_msaa::chosen(1))),
                    };
                    screen.target = GameTarget::new(screen.gl, screen.cover.array, width, height, level);
                    if let Some(target) = screen.target.as_mut() {
                        target.bind(screen.gl);
                        target.log_anti_aliasing();
                    }
                }
            }
        }
        if !self.fullscreen {
            // A window is sized in the desktop's units: this many give it the
            // frame's pixels.
            unsafe {
                let density = (self.pixel_density)(self.window).max(1.0);
                let units = |pixels: i32| (pixels as f32 / density).round() as i32;
                (self.set_window_size)(self.window, units(width), units(height));
            }
        }
    }
}

impl Video {
    /// Replaces the 640x480 texture with one for Glide's larger picture.
    pub fn use_glide_size(&mut self, width: usize, height: usize) {
        unsafe {
            let texture = (self.create_texture)(self.renderer, PIXELFORMAT_XRGB8888, TEXTUREACCESS_STREAMING, width as c_int, height as c_int);
            if !texture.is_null() {
                self.texture = texture;
            }
        }
    }
}

/// Shows an error to the player, in a box if SDL3 can, and always on the console.
pub fn show_error(title: &str, text: &str) {
    eprintln!("{text}");
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return;
        }
        let show: unsafe extern "C" fn(u32, *const c_char, *const c_char, Pointer) -> bool = symbol(library, "SDL_ShowSimpleMessageBox");
        let (title, text) = (CString::new(title).unwrap(), CString::new(text).unwrap());
        show(MESSAGEBOX_ERROR, title.as_ptr(), text.as_ptr(), std::ptr::null_mut());
    }
}

/// Asks the player a yes or no question over the game's window, for mods,
/// with the mouse, keys or a controller. See `dialog`. With no window, as in
/// scripted runs, the answer is the script's, yes unless an `answer:no` step
/// said otherwise.
pub fn ask(cpu: &mut Cpu, title: &str, text: &str, yes: &str, no: &str) -> bool {
    if cpu.host.video.is_none() || cpu.host.script.scripted {
        println!("question: {title} {}", if cpu.host.script.answer { yes } else { no });
        // A scripted run with a display shows the question once, so that a
        // `window` step can photograph it, and doesn't wait for an answer.
        if cpu.host.video.is_some() {
            dialog::show_once(cpu, title, text, yes, no);
        }
        return cpu.host.script.answer;
    }
    dialog::run(cpu, title, text, yes, no)
}

/// The character Windows sends (WM_CHAR) for a key's press: `key` is its SDL
/// code without modifiers, `modified` the one with those held.
fn typed_character(key: u32, modified: u32) -> Option<u32> {
    // Windows sends a character for Enter, Backspace, Tab and Escape too, and
    // text fields such as a save's name wait for it.
    if matches!(key, 8 | 9 | 13 | 27) {
        Some(key)
    } else {
        (32..127).contains(&modified).then_some(modified)
    }
}

#[cfg(test)]
#[test]
fn what_is_typed_follows_the_modifiers() {
    let character = |key: char, modified: char| typed_character(key as u32, modified as u32).and_then(char::from_u32);
    assert_eq!(character('-', '_'), Some('_'));
    assert_eq!(character('a', 'A'), Some('A'));
    // German: AltGr on the key of the sharp s gives a backslash.
    assert_eq!(character('ß', '\\'), Some('\\'));
    // Shift on the key left of 1 gives a degree sign, which isn't passed on.
    assert_eq!(character('^', '°'), None);
    assert_eq!(character('\r', '\r'), Some('\r'));
    assert_eq!(typed_character(0x4000_004f, 0x4000_004f), None);
}

/// Windows virtual-key codes for the SDL keys the game cares about.
fn virtual_key(key: u32) -> Option<u32> {
    const SCANCODE_MASK: u32 = 0x4000_0000;
    Some(match key {
        97..=122 => key - 32,
        48..=57 | 13 | 27 | 8 | 9 | 32 => key,
        0x4000_004f => 0x27, // Right.
        0x4000_0050 => 0x25, // Left.
        0x4000_0051 => 0x28, // Down.
        0x4000_0052 => 0x26, // Up.
        0x4000_004a => 0x24, // Home.
        0x4000_004d => 0x23, // End.
        0x4000_004b => 0x21, // Page up.
        0x4000_004e => 0x22, // Page down.
        0x4000_0049 => 0x2d, // Insert.
        127 => 0x2e,         // Delete.
        0x4000_00e0 | 0x4000_00e4 => 0x11, // Ctrl.
        0x4000_00e1 | 0x4000_00e5 => 0x10, // Shift.
        0x4000_00e2 | 0x4000_00e6 => 0x12, // Alt.
        _ if key & SCANCODE_MASK != 0 && (0x3a..=0x45).contains(&(key & 0xff)) => 0x70 + (key & 0xff) - 0x3a,
        _ => return None,
    })
}

/// A key message's lParam bit: the key is one of the extended keys (the
/// arrows, Home, End and the others of their block, right Ctrl and Alt,
/// keypad Enter and slash).
const EXTENDED_KEY: u32 = 1 << 24;

/// The lParam Windows gives a key message for an SDL scancode (USB HID usage):
/// the PC keyboard's set-1 scan code in bits 16-23, and the extended bit.
/// Quake 3's engines read the key from these, not from the virtual key, so
/// a layout's keys sit where the player's keyboard has them.
pub fn key_lparam(scancode: u32) -> Option<u32> {
    const LETTERS: [u32; 26] = [30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50, 49, 24, 25, 16, 19, 31, 20, 22, 47, 17, 45, 21, 44];
    let (code, extended) = match scancode {
        4..=29 => (LETTERS[(scancode - 4) as usize], false),
        30..=39 => (scancode - 28, false), // 1 to 9, then 0.
        40 => (28, false),                 // Enter.
        41 => (1, false),                  // Escape.
        42 => (14, false),                 // Backspace.
        43 => (15, false),                 // Tab.
        44 => (57, false),                 // Space.
        45 => (12, false),
        46 => (13, false),
        47 => (26, false),
        48 => (27, false),
        49 | 50 => (43, false), // Backslash (and the ISO key beside Enter).
        51 => (39, false),
        52 => (40, false),
        53 => (41, false), // Grave: the console.
        54 => (51, false),
        55 => (52, false),
        56 => (53, false),
        57 => (58, false),                 // Caps Lock.
        58..=67 => (scancode + 1, false),  // F1 to F10.
        68 => (87, false),
        69 => (88, false),
        71 => (70, false), // Scroll Lock.
        72 => (69, false), // Pause.
        73 => (82, true),
        74 => (71, true),
        75 => (73, true),
        76 => (83, true),
        77 => (79, true),
        78 => (81, true),
        79 => (77, true), // Right.
        80 => (75, true), // Left.
        81 => (80, true), // Down.
        82 => (72, true), // Up.
        83 => (69, false), // Num Lock.
        84 => (53, true),
        85 => (55, false),
        86 => (74, false),
        87 => (78, false),
        88 => (28, true), // Keypad Enter.
        89..=97 => ([79, 80, 81, 75, 76, 77, 71, 72, 73][(scancode - 89) as usize], false),
        98 => (82, false),
        99 => (83, false),
        100 => (86, false), // The ISO key left of Z (< > on German keyboards).
        224 => (29, false),
        225 => (42, false),
        226 => (56, false),
        228 => (29, true),
        229 => (54, false),
        230 => (56, true),
        _ => return None,
    };
    Some(code << 16 | if extended { EXTENDED_KEY } else { 0 })
}

/// Windows' MK_ flags for the SDL buttons held (bit N for button N).
fn mouse_keys(buttons: u32) -> u32 {
    let mut keys = 0;
    for (button, flag) in [(1, MK_LBUTTON), (2, MK_MBUTTON), (3, MK_RBUTTON)] {
        if buttons & (1 << button) != 0 {
            keys |= flag;
        }
    }
    keys
}

/// The mouse buttons every mouse message reports as held: the mouse's own, and
/// the left one while the controller's South is clicking in a menu. Every
/// sender of a mouse message needs this, since the engine releases whatever the
/// message leaves out.
pub fn held_keys(cpu: &Cpu) -> u32 {
    let mouse = cpu.host.video.as_ref().map_or(0, |video| mouse_keys(video.buttons));
    mouse | if cpu.host.pad.clicking { MK_LBUTTON } else { 0 }
}

/// For the script steps: a mouse event as SDL would deliver it, through the
/// same code as a real one. `button` 1-3 presses or releases that button; 0
/// moves the pointer by (dx, dy) window pixels.
pub(crate) fn script_mouse(cpu: &mut Cpu, button: u8, down: bool, dx: f32, dy: f32) {
    if cpu.host.video.is_none() {
        return;
    }
    let mut event = Event([0; 128]);
    let kind = if button == 0 {
        EVENT_MOUSE_MOTION
    } else if down {
        EVENT_MOUSE_BUTTON_DOWN
    } else {
        EVENT_MOUSE_BUTTON_UP
    };
    event.0[0..4].copy_from_slice(&kind.to_le_bytes());
    event.0[24] = button;
    event.set_f32(36, dx);
    event.set_f32(40, dy);
    handle_event(cpu, &event);
}

/// For the script's `wheel` step: the wheel turned by `notches`, positive away
/// from the player.
pub(crate) fn script_wheel(cpu: &mut Cpu, notches: f32) {
    if cpu.host.video.is_none() {
        return;
    }
    let mut event = Event([0; 128]);
    event.0[0..4].copy_from_slice(&EVENT_MOUSE_WHEEL.to_le_bytes());
    event.set_f32(28, notches);
    handle_event(cpu, &event);
}

pub(crate) fn handle_event(cpu: &mut Cpu, event: &Event) {
    match event.u32_at(0) {
        EVENT_QUIT => std::process::exit(0),
        EVENT_MOUSE_MOTION => {
            let video = cpu.host.video.as_mut().unwrap();
            if !video.relative {
                // The game has the mouse to itself, as the fullscreen original
                // did: the window holds on to it, so the pointer can't leave
                // the picture into the letterbox bars, where the game's pointer
                // would stay at the edge until the cursor came back. Dialogs
                // drawn by the runtime release it while they are open.
                video.relative = true;
                video.remainder = (0.0, 0.0);
                unsafe { (video.set_relative)(video.window, true) };
            }
            let (x, y) = if video.relative {
                // The game put the cursor back where the drag began: add the
                // travel to that, in game pixels.
                let (dx, dy) = (event.f32_at(36) + video.remainder.0, event.f32_at(40) + video.remainder.1);
                video.remainder = (dx.fract(), dy.fract());
                let (x, y) = cpu.host.pointer;
                ((x as f32 + dx.trunc()).clamp(0.0, 639.0) as u32, (y as f32 + dy.trunc()).clamp(0.0, 479.0) as u32)
            } else {
                (event.f32_at(28).clamp(0.0, 639.0) as u32, event.f32_at(32).clamp(0.0, 479.0) as u32)
            };
            cpu.host.pointer = (x, y);
            // The engine reads the held buttons from every mouse message,
            // moves included: a move with none held releases them all, so
            // a held attack ended with the first pixel of movement
            // (hmf2-rust issue 2).
            let held = held_keys(cpu);
            cpu.host.post((WM_MOUSEMOVE, held, x | (y << 16)));
        }
        kind @ (EVENT_MOUSE_BUTTON_DOWN | EVENT_MOUSE_BUTTON_UP) => {
            let down = kind == EVENT_MOUSE_BUTTON_DOWN;
            let (x, y) = cpu.host.pointer;
            let video = cpu.host.video.as_mut().unwrap();
            let bit = 1u32 << (event.0[24] & 31);
            video.buttons = if down { video.buttons | bit } else { video.buttons & !bit };
            let position = x | (y << 16);
            // wParam holds every button still down, as Windows gives it: the
            // engine compares it with the buttons it saw last, so a release
            // of one mustn't read as a release of all.
            let button = event.0[24];
            let held = held_keys(cpu);
            match button {
                1 =>cpu.host.post((if down { WM_LBUTTONDOWN } else { WM_LBUTTONUP }, held, position)),
                2 => cpu.host.post((if down { WM_MBUTTONDOWN } else { WM_MBUTTONUP }, held, position)),
                3 => cpu.host.post((if down { WM_RBUTTONDOWN } else { WM_RBUTTONUP }, held, position)),
                _ => {}
            }
        }
        EVENT_MOUSE_WHEEL => {
            let video = cpu.host.video.as_mut().unwrap();
            // Whole notches only; a smooth wheel's fractions add up.
            let travel = video.wheel + event.f32_at(28) * WHEEL_DELTA;
            let notches = (travel / WHEEL_DELTA).trunc();
            video.wheel = travel - notches * WHEEL_DELTA;
            if notches != 0.0 {
                let delta = (notches * WHEEL_DELTA) as i32 as u32 & 0xffff;
                let held = held_keys(cpu);
                let (x, y) = cpu.host.pointer;
                cpu.host.post((WM_MOUSEWHEEL, delta << 16 | held, x | (y << 16)));
            }
        }
        EVENT_GAMEPAD_ADDED => {
            if let Some(video) = cpu.host.video.as_ref() {
                unsafe { (video.open_gamepad)(event.u32_at(16)) };
            }
        }
        EVENT_GAMEPAD_REMOVED => gamepad::removed(cpu),
        EVENT_GAMEPAD_AXIS => {
            let value = i16::from_le_bytes([event.0[24], event.0[25]]);
            gamepad::set_axis(cpu, event.0[20], value as f32 / i16::MAX as f32);
        }
        kind @ (EVENT_GAMEPAD_BUTTON_DOWN | EVENT_GAMEPAD_BUTTON_UP) => {
            let down = kind == EVENT_GAMEPAD_BUTTON_DOWN;
            // A button the player made a hotkey does that and doesn't reach the game.
            if run_hotkey(cpu, hotkeys::action(hotkeys::pad(event.0[20])), down) {
                return;
            }
            gamepad::set_button(cpu, event.0[20], down);
        }
        kind @ (EVENT_KEY_DOWN | EVENT_KEY_UP) => {
            let key = event.u32_at(28);
            let down = kind == EVENT_KEY_DOWN;
            // The port's own keys, as the launcher's "Hotkeys..." page set them.
            if run_hotkey(cpu, hotkeys::action(key), down) {
                return;
            }
            let scancode = event.u32_at(24);
            cpu.host.input.key(scancode, down);
            let lparam = key_lparam(scancode);
            let code = virtual_key(key);
            if code.is_some() || lparam.is_some() {
                // Windows sets bit 31 on a key's release (and 30, it was down).
                let lparam = lparam.unwrap_or(0) | 1 | if down { 0 } else { 0xc000_0000 };
                cpu.host.post((if down { WM_KEYDOWN } else { WM_KEYUP }, code.unwrap_or(0), lparam));
                if down {
                    // The key's own code ignores Shift and AltGr: what's typed
                    // with them held, such as an underscore, is asked for.
                    let modifiers = u16::from_le_bytes([event.0[32], event.0[33]]);
                    let modified = cpu.host.video.as_ref().map_or(key, |video| unsafe { (video.key_from_scancode)(scancode as c_int, modifiers, false) });
                    if let Some(character) = typed_character(key, modified) {
                        cpu.host.post((WM_CHAR, character, 0));
                    }
                }
            }
        }
        _ => {}
    }
}

/// Turns waiting for the display's refresh on or off, says which, and keeps the
/// choice for the next start. Scripted runs don't keep it, so one test run can't
/// change the next.
fn toggle_vsync(cpu: &mut Cpu) {
    use crate::host::hotkeys;
    let Some(video) = cpu.host.video.as_mut() else { return };
    let wanted = !video.vsync;
    let on = video.set_vsync(wanted);
    if on != wanted {
        crate::host::show_note(cpu, "VSync can't be changed here");
        return;
    }
    if !cpu.host.script.scripted {
        crate::host::launcher::save_setting(cpu.host.title, "vsync", if on { "1" } else { "0" });
    }
    let key = hotkeys::display_name(hotkeys::key(hotkeys::VSYNC));
    crate::host::show_note(cpu, &format!("VSync {} ({key})", if on { "on" } else { "off" }));
}

/// Steps anti-aliasing to the next level the graphics card offers (off, 2x, 4x, 8x), says which,
/// and keeps it for the next start, as the launcher's row would. Scripted runs don't keep it.
fn step_anti_aliasing(cpu: &mut Cpu) {
    use crate::host::hotkeys;
    let Some(video) = cpu.host.video.as_mut() else { return };
    let (now, most) = video.anti_aliasing();
    let level = recomp_msaa::next(now, most);
    let drawn = video.set_anti_aliasing(level);
    let (level, _) = video.anti_aliasing();
    if !cpu.host.script.scripted && most > 1 {
        crate::host::launcher::save_setting(cpu.host.title, "msaa", &level.to_string());
    }
    let key = hotkeys::display_name(hotkeys::key(hotkeys::ANTI_ALIASING));
    let note = if drawn { recomp_msaa::note(level, most, &key) } else { format!("Anti-aliasing {level}x failed here ({key})") };
    crate::host::show_note(cpu, &note);
}

/// A script's `hotkey:NAME` step: does what pressing that hotkey's key does.
pub fn script_hotkey(cpu: &mut Cpu, name: &str) {
    use crate::host::hotkeys;
    let Some(index) = hotkeys::HOTKEYS.iter().position(|hotkey| hotkey.name == name) else {
        println!("no hotkey {name}");
        return;
    };
    println!("hotkey {name}");
    run_hotkey(cpu, hotkeys::action(hotkeys::key(index)), true);
}

/// Does what a hotkey (a key or controller button the launcher's "Hotkeys..." page set)
/// stands for, on its press. True when it was one, so the game doesn't get it. F9 isn't
/// one: no FAKK 2 mod counts it, and it's the game's own quick load.
fn run_hotkey(cpu: &mut Cpu, hotkey: Option<usize>, down: bool) -> bool {
    let Some(hotkey) = hotkey else { return false };
    if !down {
        return true;
    }
    match hotkey {
        hotkeys::ANTI_ALIASING => step_anti_aliasing(cpu),
        hotkeys::STATS => toggle_stats(cpu),
        hotkeys::VSYNC => toggle_vsync(cpu),
        // The HUD size is the port's; the game binds nothing to F8.
        hotkeys::HUD_SIZE => cpu.host.f8_presses += 1,
        hotkeys::FULLSCREEN => {
            if let Some(video) = cpu.host.video.as_mut() {
                video.fullscreen = !video.fullscreen;
                unsafe { (video.set_fullscreen)(video.window, video.fullscreen) };
            }
        }
        _ => {}
    }
    true
}

/// Reads input and shows the current frame, at most once per display refresh.
pub fn pump(cpu: &mut Cpu) {
    let Some(mut video) = cpu.host.video.take() else { return };
    let mut event = Event([0; 128]);
    while unsafe { (video.poll_event)(&mut event) } {
        video.convert(&mut event);
        cpu.host.video = Some(video);
        handle_event(cpu, &event);
        video = cpu.host.video.take().unwrap();
    }
    // Show every new frame: a Glide swap or a DirectDraw Flip. Waiting a full
    // refresh since the last present instead skipped every other Flip, since
    // presents run a little after the flips, so 60 game frames showed as 30.
    // Glide only changes at a swap, so showing it again would only cost time.
    // A screen drawn straight to the front buffer never flips, so DirectDraw is
    // still shown once a refresh when the game hasn't flipped for a while, as
    // Incubation's menus do with the software renderer. Those refreshes are its
    // frames for the counter, since no Flip times them.
    let glide = cpu.host.glide.as_ref().map(|glide| glide.updates);
    let frame = (glide.is_some(), glide.unwrap_or(cpu.host.draw.frames));
    let new_frame = Some(frame) != video.shown_frame;
    let since_present = video.last_present.elapsed();
    let not_flipping = glide.is_none() && cpu.host.draw.last_flip.elapsed() >= NOT_FLIPPING && since_present >= REFRESH;
    if not_flipping && !new_frame {
        video.record_frame(since_present.as_secs_f32() * 1000.0);
    }
    if new_frame || not_flipping {
        video.shown_frame = Some(frame);
        if video.gl.is_some() {
            // With OpenGL the picture is a texture already when the card
            // drew it, and otherwise its pixels become one.
            let from_card = crate::host::glide::front_texture(cpu).map(Picture::Texture);
            let from_processor = crate::host::glide::front(cpu)
                .map(|(width, height, pixels)| Picture::Pixels(pixels.as_ptr() as *const c_void, width as c_int, height as c_int, gl::BGRA, gl::UNSIGNED_BYTE));
            let picture = from_card.or(from_processor).or_else(|| {
                let (pixels, _) = crate::host::ddraw::frame_for_window(cpu)?;
                Some(Picture::Pixels(pixels as *const c_void, WIDTH, HEIGHT, gl::RGB, gl::UNSIGNED_SHORT_5_6_5))
            });
            if let Some(picture) = picture {
                let started = Instant::now();
                let hud = (video.stats || video.note_showing()).then(|| video.hud_for_gl()).flatten();
                if let Some((renderer, scale)) = hud {
                    video.draw_hud(renderer, scale);
                }
                if let Some(screen) = video.gl.as_mut() {
                    screen.hud_shown = hud.is_some();
                }
                video.present_gl(picture, false);
                cpu.host.presented += started.elapsed().as_secs_f64();
                video.last_present = Instant::now();
            }
            cpu.host.video = Some(video);
            return;
        }
        let frame = match crate::host::glide::front(cpu) {
            Some((width, _, pixels)) => Some((pixels.as_ptr() as *const c_void, width as c_int * 4)),
            None => crate::host::ddraw::frame_for_window(cpu).map(|(pixels, pitch)| (pixels as *const c_void, pitch as c_int)),
        };
        if let Some((pixels, pitch)) = frame {
            let started = Instant::now();
            unsafe {
                (video.update_texture)(video.texture, std::ptr::null(), pixels, pitch);
                // The bars beside the picture take the draw colour, which the
                // frame counter leaves white.
                (video.set_color)(video.renderer, 0, 0, 0, 255);
                (video.render_clear)(video.renderer);
                (video.render_texture)(video.renderer, video.texture, std::ptr::null(), std::ptr::null());
                video.draw_hud(video.renderer, 1.0);
                (video.render_present)(video.renderer);
            }
            cpu.host.presented += started.elapsed().as_secs_f64();
            video.last_present = Instant::now();
        }
    }
    cpu.host.video = Some(video);
}

#[cfg(test)]
mod tests {
    use super::*;
}
