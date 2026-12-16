//! A settings screen before the game starts: the game folder, how sharp 3D is,
//! window or fullscreen, the game's own switches, and the mods that can be
//! turned off, on tabs (Main, Graphics, Sound, Hotkeys, Advanced). It writes in the
//! shared host crate's bitmap fonts (`recomp_host::font`), works with the mouse, the keyboard
//! and a controller (LB and RB change tabs), and keeps the choices for next time.

use crate::host::{disc, hotkeys};
use crate::host::video::{symbol, Event};
use crate::loader::{self, Game, Settings};
use crate::sys;
use recomp_host::folder_names;
use recomp_host::font;
// The launcher's logical screen, the same in every runtime.
use recomp_host::screen::{HEIGHT, MARGIN, WIDTH};
use recomp_host::tabs::{self, Tab};
// Where settings and files go is the host crate's, the same code in every runtime.
pub(crate) use recomp_host::settings::{files_folder, program_folder, program_name, xdg_on};
use recomp_host::settings::{settings_beside_program, with_setting, OLD_SETTINGS_FILE, SETTINGS_HEADER, SETTINGS_OWNER, USER_SETTINGS_FILE, XDG_OFFERED};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::Mutex;

mod speakers;
pub use speakers::run as speaker_test;

type Pointer = *mut c_void;

const INIT_VIDEO: u32 = 0x20;
const INIT_GAMEPAD: u32 = 0x2000;
const WINDOW_RESIZABLE: u64 = 0x20;
const LOGICAL_LETTERBOX: c_int = 2;
const PIXELFORMAT_RGBA32: u32 = 0x1676_2004;
const ICON_SIZE: c_int = 64;
const EVENT_QUIT: u32 = 0x100;
const EVENT_KEY_DOWN: u32 = 0x300;
const EVENT_MOUSE_MOTION: u32 = 0x400;
const EVENT_MOUSE_BUTTON_DOWN: u32 = 0x401;
const EVENT_MOUSE_WHEEL: u32 = 0x403;
const EVENT_GAMEPAD_BUTTON_DOWN: u32 = 0x651;
const EVENT_GAMEPAD_ADDED: u32 = 0x653;
const EVENT_DROP_FILE: u32 = 0x1000;
const KEY_RETURN: u32 = 13;
const KEY_ESCAPE: u32 = 27;
const KEY_SPACE: u32 = 32;
const KEY_C: u32 = 'c' as u32;
const KEY_RIGHT: u32 = 0x4000_004f;
const KEY_LEFT: u32 = 0x4000_0050;
const KEY_DOWN: u32 = 0x4000_0051;
const KEY_UP: u32 = 0x4000_0052;
const BUTTON_SOUTH: u8 = 0;
const BUTTON_EAST: u8 = 1;
const BUTTON_WEST: u8 = 2;
const KEY_BACKSPACE: u32 = 8;
const KEY_DELETE: u32 = 0x7f;
const BUTTON_START: u8 = 6;
const BUTTON_UP: u8 = 11;
const BUTTON_DOWN: u8 = 12;
const BUTTON_LEFT: u8 = 13;
const BUTTON_RIGHT: u8 = 14;

/// The screen is laid out at 320x240 (`recomp_host::screen`), and scaled up to the window.
/// How many characters of the usual font fit a row's line.
const LONGEST_TEXT: usize = ((WIDTH - 2.0 * MARGIN - 8.0) / 8.0) as usize;
/// The window opens at the largest whole scale of 320x240 that fits the screen's usable area
/// with room for a title bar, up to this.
const WINDOW_SCALE: c_int = 4;
/// When the screen's size isn't known: 640x480, which fits a 1024x768 screen.
const FALLBACK_WINDOW_SCALE: c_int = 2;
/// Room for the window's title bar and frame, which the usable area doesn't take off.
const WINDOW_FRAME: c_int = 48;

/// The window's scale for a usable screen area of `usable` (width, height), if known.
fn window_scale(usable: Option<(c_int, c_int)>) -> c_int {
    match usable {
        Some((width, height)) if width > 0 && height > 0 => {
            let fits = (width / WIDTH as c_int).min((height - WINDOW_FRAME) / HEIGHT as c_int);
            fits.clamp(1, WINDOW_SCALE)
        }
        _ => FALLBACK_WINDOW_SCALE,
    }
}
/// How many characters of the small font (6 pixels wide) fit a line, such as the game folder's
/// path, which is written small so a long one fits on two lines.
const SMALL_LONGEST: usize = ((WIDTH - 2.0 * MARGIN - 8.0) / 6.0) as usize;
/// The header line `TITLE - RUST - version` gets the window's width less 4
/// pixels at each side. The recompiler refuses a title too long for it even in
/// the small font (`HEADER_LONGEST` in its `main.rs`), so it's never cut off.
const HEADER_ROOM: f32 = WIDTH - 8.0;
/// The height of the header's text line for the plain look; the leather plaque and the metal
/// bar have their own middles.
const HEADER_MIDDLE: f32 = 16.0;

/// The font the header is written in: the usual one, or the small one when that doesn't fit.
fn header_font(title: &str, version: &str) -> &'static font::Font {
    let characters = title.chars().count() + " - RUST - ".len() + version.chars().count();
    if characters as f32 * font::NORMAL.width <= HEADER_ROOM { &font::NORMAL } else { &font::SMALL }
}
const FRAME_MILLISECONDS: u32 = 16;
const FIRST_SCALE: u32 = 1;
const LAST_SCALE: u32 = 6;

pub enum Outcome {
    Start(Settings),
    Quit,
    /// SDL couldn't open a window, so the game goes on with what it had.
    Unavailable(Settings),
}

/// The launcher shows unless `--play` is given, or a run is scripted or headless.
pub fn wanted(arguments: &[String]) -> bool {
    let scripted = std::env::var("RECOMP_SCRIPT").is_ok_and(|script| !script.trim().is_empty());
    let play = arguments.iter().any(|argument| argument.eq_ignore_ascii_case("--play"));
    !play && !scripted && std::env::var_os("RECOMP_HEADLESS").is_none()
}

/// Whether this start skips the launcher, as its "Skip launcher next time" row chose, and if so
/// fills `settings` with what was saved. The launcher still opens with `--launcher`, with Shift
/// held as the program starts, and when the saved game folder no longer checks out.
pub fn skipped(game: &Game, arguments: &[String], settings: &mut Settings) -> bool {
    if arguments.iter().any(|argument| argument.eq_ignore_ascii_case("--launcher")) {
        return false;
    }
    let gave_folder = arguments.iter().any(|argument| !argument.starts_with("--"));
    load(game, settings, gave_folder);
    if !settings.skip_launcher {
        return false;
    }
    if shift_held() {
        note("Shift held: showing the launcher");
        return false;
    }
    let (status, ok) = folder_status(game, &settings.folder, &settings.patch);
    if !ok {
        note(&format!("launcher skipping is on, but the game folder no longer checks out ({status}): showing it"));
        return false;
    }
    // A disc image or a read-only folder needs the launcher to unpack or copy it, and
    // the CD to install from it.
    let path = std::path::Path::new(&settings.folder);
    if disc::is_image(path) || !disc::is_writable(path) || loader::check_files(game, &settings.folder).is_err() {
        return false;
    }
    note("skipped, as chosen; --launcher or Shift at start brings it back");
    note_settings(game, settings);
    true
}

/// Whether a Shift key is held now, before any window of ours is open.
fn shift_held() -> bool {
    #[cfg(windows)]
    {
        extern "system" {
            fn GetAsyncKeyState(key: i32) -> i16;
        }
        const VK_SHIFT: i32 = 0x10;
        unsafe { GetAsyncKeyState(VK_SHIFT) < 0 }
    }
    #[cfg(not(windows))]
    unsafe {
        // SDL knows the keyboard only for a window that has the focus, so on Linux this
        // finds Shift only where the system tells SDL at once; `--launcher` always works.
        let library = sys::open_sdl();
        if library.is_null() {
            return false;
        }
        let init: unsafe extern "C" fn(u32) -> bool = symbol(library, "SDL_Init");
        if !init(INIT_VIDEO) {
            return false;
        }
        let pump: unsafe extern "C" fn() = symbol(library, "SDL_PumpEvents");
        let modifiers: unsafe extern "C" fn() -> u16 = symbol(library, "SDL_GetModState");
        pump();
        const SHIFT: u16 = 0x0003;
        modifiers() & SHIFT != 0
    }
}

/// Reads the hotkeys from the saved settings, for every start, the launcher's or not.
pub fn load_hotkeys(game: &Game) {
    let beside = read_beside_program(game);
    let Some(text) = beside.or_else(|| settings_path(game).and_then(|path| std::fs::read_to_string(path).ok())) else { return };
    for line in text.lines() {
        if let Some((key, value)) = line.split_once('=') {
            hotkeys::read_setting(key.trim(), value);
        }
    }
}

/// A step of the launcher in `<program>.log`, written at once in case the next one crashes.
pub(crate) fn note(text: &str) {
    crate::runlog::line(&format!("launcher: {text}"));
}

fn note_settings(game: &Game, settings: &Settings) {
    let renderer = game.renderers.get(settings.renderer).map_or("the game's only one", |(_, label)| *label);
    note(&format!(
        "game {:?}, renderer {renderer}, scale {}, fullscreen {}, vsync {}, anti-aliasing {}x, 3D on the processor {}",
        settings.folder, settings.scale, settings.fullscreen, settings.vsync, settings.msaa, settings.processor
    ));
}

/// Why SDL couldn't do what was asked.
fn sdl_error() -> String {
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return "SDL3 couldn't be loaded".to_string();
        }
        let error: unsafe extern "C" fn() -> *const c_char = symbol(library, "SDL_GetError");
        CStr::from_ptr(error()).to_string_lossy().into_owned()
    }
}

/// The folder `settings_path` is in, for `recomp.log` when the program's folder is read-only.
pub(crate) fn settings_folder(game: &Game) -> Option<std::path::PathBuf> {
    Some(settings_path(game)?.parent()?.to_path_buf())
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Row {
    /// Picks a folder in a folder dialog. The folder itself is shown above the rows, as
    /// information.
    Folder,
    /// Picks a disc image, or the game folder by a file in it such as the program.
    File,
    /// Picks the 1.02 patch file, for the game's CD whose programs aren't 1.02
    /// (`cd_install`). Offered only then.
    Patch,
    Scale,
    /// Whether the graphics card or the processor draws Glide.
    Drawing,
    Display,
    /// Anti-aliasing of the game's OpenGL frame (`recomp_msaa`): Off, 2x, 4x, 8x.
    Msaa,
    Renderer,
    /// Whether each picture waits for the display's refresh. Off by default (user, 2026-12-11).
    Vsync,
    Language,
    /// Which pack of the language disc (`language_pack`), or the installed
    /// language. The disc is picked on the "Choose a disc image" row: a CD
    /// that isn't the game but holds its languages becomes the language disc.
    LanguagePack,
    Switch(usize),
    Mod(usize),
    /// Where settings, `recomp.log` and unpacked discs go: beside the program or in the XDG
    /// folders (Linux only).
    Files,
    /// Whether later starts go straight into the game. Offered once the game folder checks out.
    SkipLauncher,
    /// A key the port adds, on the Hotkeys tab: Enter waits for its new key.
    Hotkey(usize),
    /// Puts every hotkey back to its default.
    HotkeysReset,
    /// Opens the speaker test (`speakers`), on the Sound tab: this port has surround sound.
    SpeakerTest,
    Start,
    Quit,
}

/// Where a folder chosen in SDL's dialog arrives, from its callback.
static PICKED: Mutex<Option<String>> = Mutex::new(None);

unsafe extern "C" fn folder_picked(_: *mut c_void, list: *const *const c_char, _: c_int) {
    if list.is_null() || (*list).is_null() {
        return; // Cancelled, or the system has no folder dialog.
    }
    let folder = CStr::from_ptr(*list).to_string_lossy().into_owned();
    *PICKED.lock().unwrap() = Some(folder);
}

/// Where the patch file chosen in the patch row's dialog arrives.
static PICKED_PATCH: Mutex<Option<String>> = Mutex::new(None);

unsafe extern "C" fn patch_picked(_: *mut c_void, list: *const *const c_char, _: c_int) {
    if list.is_null() || (*list).is_null() {
        return;
    }
    *PICKED_PATCH.lock().unwrap() = Some(CStr::from_ptr(*list).to_string_lossy().into_owned());
}

/// The patch row's texts, which share its one line (a test checks they fit).
const PATCH_LABEL: &str = "Add patch 1.02";
const PATCH_ACTION: &str = "Choose file...";

/// The warning when a disc that isn't the game's CD but holds its language packs is
/// picked as the game: it's taken as the language disc (a test checks the lines fit).
/// The game's own CD is installed from instead (`cd_install`).
const OLD_DISC_WARNING: [&str; 2] = ["Not the game: used for languages", "Game files: choose the game or CD"];

/// The language disc picked on the game's row, to be taken over.
static PICKED_DISC: Mutex<Option<String>> = Mutex::new(None);

/// A picked language disc's place: an image as it is, and any other file
/// (such as the CD's `AUTORUN.EXE`) for its folder.
fn disc_place(picked: &str) -> String {
    let path = std::path::Path::new(picked);
    if path.is_dir() || disc::is_image(path) {
        return picked.to_string();
    }
    path.parent().map_or(picked.to_string(), |folder| folder.display().to_string())
}

/// The language row's choices: the installed one (empty) first, then the
/// disc's, which are looked up once per disc.
fn pack_choices(disc_place: &str) -> Vec<&'static str> {
    static KNOWN: Mutex<Option<(String, Vec<&'static str>)>> = Mutex::new(None);
    let mut known = KNOWN.lock().unwrap();
    if known.as_ref().is_none_or(|(place, _)| place != disc_place) {
        *known = Some((disc_place.to_string(), super::language_pack::available(disc_place)));
    }
    let languages = &known.as_ref().unwrap().1;
    std::iter::once("").chain(languages.iter().copied()).collect()
}

/// What the player picked or dropped, as the game's place: a disc image stays as it is, a
/// folder that holds only a disc image (a `.bin` and its `.cue`) stands for that image, and
/// any other file, such as the game's program, stands for the folder it's in.
fn game_place(game: &Game, picked: &str) -> String {
    let path = std::path::Path::new(picked);
    if path.is_dir() {
        if loader::check_files(game, picked).is_err() {
            // A mounted CD or DVD whose game is somewhere on it stands for its drive.
            if let Some(drive) = loader::disc_drive(path).filter(|drive| loader::check_image(game, drive).is_ok()) {
                return drive.display().to_string();
            }
            if let Some(image) = disc::image_in(path).filter(|image| disc::Disc::open(image).is_ok()) {
                return image.display().to_string();
            }
        }
        return picked.to_string();
    }
    if disc::is_image(path) && disc::Disc::open(path).is_ok() {
        return picked.to_string();
    }
    path.parent().map_or(picked.to_string(), |folder| folder.display().to_string())
}

/// Unpacks a chosen disc image beside the program, showing how far it is, and returns the
/// game's folder there.
fn unpack_image(sdl: &Sdl, game: &Game, image: &str) -> Result<String, String> {
    loader::unpack_image(game, std::path::Path::new(image), &mut progress_screen(sdl, game, "Unpacking the disc"))
}

/// Copies a game folder that can't be written to, such as a mounted disc, beside the
/// program, showing how far it is.
fn copy_read_only(sdl: &Sdl, game: &Game, folder: &str) -> Result<String, String> {
    loader::copy_read_only(game, folder, &mut progress_screen(sdl, game, "Copying the game from the disc"))
}

fn progress_screen<'a>(sdl: &'a Sdl, game: &'a Game, label: &'a str) -> impl FnMut(u64, u64) + 'a {
    let mut shown = u64::MAX;
    let mut event = Event([0; 128]);
    move |written, total| {
        let percent = written * 100 / total.max(1);
        if percent == shown {
            return;
        }
        shown = percent;
        // Reading the events keeps the system from calling the window frozen.
        while unsafe { (sdl.poll)(&mut event) } {}
        sdl.background();
        sdl.header(&game.title.to_uppercase(), game.version);
        let text = format!("{label}: {percent}%");
        sdl.write((WIDTH - font::NORMAL.text_width(&text)) / 2.0, HEIGHT / 2.0 - 22.0, &text, theme().text);
        let bar = [MARGIN, HEIGHT / 2.0 + 4.0, WIDTH - 2.0 * MARGIN, 10.0];
        sdl.rect(bar, theme().panel, true);
        sdl.rect([bar[0], bar[1], bar[2] * percent as f32 / 100.0, bar[3]], theme().border, true);
        unsafe { (sdl.present)(sdl.renderer) };
    }
}

/// Where a dialog opens: the chosen folder, or the folder of the chosen file, if it's there,
/// else the program's folder. A folder that doesn't exist, such as the default `game`, makes
/// some dialogs fail to open.
fn dialog_start(chosen: &str) -> CString {
    let path = std::path::Path::new(chosen);
    let folder = if path.is_dir() { Some(path.to_path_buf()) } else if path.is_file() { path.parent().map(|p| p.to_path_buf()) } else { None };
    let start = match folder {
        Some(folder) => absolute(&folder.display().to_string()),
        None => program_folder().map(|p| p.display().to_string()).unwrap_or_default(),
    };
    let start = if start.ends_with(std::path::MAIN_SEPARATOR) { start } else { format!("{start}{}", std::path::MAIN_SEPARATOR) };
    CString::new(start).unwrap_or_default()
}

struct Sdl {
    window: Pointer,
    renderer: Pointer,
    set_color: unsafe extern "C" fn(Pointer, u8, u8, u8, u8) -> bool,
    clear: unsafe extern "C" fn(Pointer) -> bool,
    fill_rect: unsafe extern "C" fn(Pointer, *const f32) -> bool,
    outline: unsafe extern "C" fn(Pointer, *const f32) -> bool,
    /// Fills many rectangles at once: how the bitmap fonts' letters are drawn.
    fill_rects: unsafe extern "C" fn(Pointer, *const [f32; 4], c_int) -> bool,
    present: unsafe extern "C" fn(Pointer) -> bool,
    poll: unsafe extern "C" fn(*mut Event) -> bool,
    convert: unsafe extern "C" fn(Pointer, *mut Event) -> bool,
    pick_folder: unsafe extern "C" fn(unsafe extern "C" fn(*mut c_void, *const *const c_char, c_int), *mut c_void, Pointer, *const c_char, bool),
    pick_file: unsafe extern "C" fn(unsafe extern "C" fn(*mut c_void, *const *const c_char, c_int), *mut c_void, Pointer, *const c_void, c_int, *const c_char, bool),
    set_scale: unsafe extern "C" fn(Pointer, f32, f32) -> bool,
    set_clipboard: unsafe extern "C" fn(*const c_char) -> bool,
    open_gamepad: unsafe extern "C" fn(u32) -> Pointer,
    delay: unsafe extern "C" fn(u32),
    destroy_renderer: unsafe extern "C" fn(Pointer),
    destroy_window: unsafe extern "C" fn(Pointer),
    /// For the `launcher:NAME` script step: the drawn screen as a surface,
    /// turned into RGB.
    read_pixels: unsafe extern "C" fn(Pointer, *const c_void) -> Pointer,
    convert_surface: unsafe extern "C" fn(Pointer, u32) -> Pointer,
    destroy_surface: unsafe extern "C" fn(Pointer),
}

impl Sdl {
    fn open(game: &Game) -> Option<Sdl> {
        unsafe {
            let library = sys::open_sdl();
            if library.is_null() {
                return None;
            }
            let init: unsafe extern "C" fn(u32) -> bool = symbol(library, "SDL_Init");
            if !init(INIT_VIDEO) {
                return None;
            }
            init(INIT_GAMEPAD);
            let create_window: unsafe extern "C" fn(*const c_char, c_int, c_int, u64) -> Pointer = symbol(library, "SDL_CreateWindow");
            let title = CString::new(format!("{} - Rust - {} - Launcher", game.title, game.version)).unwrap();
            let primary: unsafe extern "C" fn() -> u32 = symbol(library, "SDL_GetPrimaryDisplay");
            let usable_bounds: unsafe extern "C" fn(u32, *mut [c_int; 4]) -> bool = symbol(library, "SDL_GetDisplayUsableBounds");
            let mut bounds = [0; 4];
            let usable = usable_bounds(primary(), &mut bounds).then_some((bounds[2], bounds[3]));
            let scale = window_scale(usable);
            let window = create_window(title.as_ptr(), WIDTH as c_int * scale, HEIGHT as c_int * scale, WINDOW_RESIZABLE);
            if window.is_null() {
                return None;
            }
            if game.icon.len() == (ICON_SIZE * ICON_SIZE * 4) as usize {
                let create_surface: unsafe extern "C" fn(c_int, c_int, u32, *const u8, c_int) -> Pointer = symbol(library, "SDL_CreateSurfaceFrom");
                let set_icon: unsafe extern "C" fn(Pointer, Pointer) -> bool = symbol(library, "SDL_SetWindowIcon");
                let surface = create_surface(ICON_SIZE, ICON_SIZE, PIXELFORMAT_RGBA32, game.icon.as_ptr(), ICON_SIZE * 4);
                if !surface.is_null() {
                    set_icon(window, surface);
                }
            }
            let create_renderer: unsafe extern "C" fn(Pointer, *const c_char) -> Pointer = symbol(library, "SDL_CreateRenderer");
            let renderer = create_renderer(window, std::ptr::null());
            if renderer.is_null() {
                return None;
            }
            let set_logical: unsafe extern "C" fn(Pointer, c_int, c_int, c_int) -> bool = symbol(library, "SDL_SetRenderLogicalPresentation");
            set_logical(renderer, WIDTH as c_int, HEIGHT as c_int, LOGICAL_LETTERBOX);
            Some(Sdl {
                window,
                renderer,
                set_color: symbol(library, "SDL_SetRenderDrawColor"),
                clear: symbol(library, "SDL_RenderClear"),
                fill_rect: symbol(library, "SDL_RenderFillRect"),
                outline: symbol(library, "SDL_RenderRect"),
                fill_rects: symbol(library, "SDL_RenderFillRects"),
                present: symbol(library, "SDL_RenderPresent"),
                poll: symbol(library, "SDL_PollEvent"),
                convert: symbol(library, "SDL_ConvertEventToRenderCoordinates"),
                pick_folder: symbol(library, "SDL_ShowOpenFolderDialog"),
                pick_file: symbol(library, "SDL_ShowOpenFileDialog"),
                set_scale: symbol(library, "SDL_SetRenderScale"),
                set_clipboard: symbol(library, "SDL_SetClipboardText"),
                open_gamepad: symbol(library, "SDL_OpenGamepad"),
                delay: symbol(library, "SDL_Delay"),
                destroy_renderer: symbol(library, "SDL_DestroyRenderer"),
                destroy_window: symbol(library, "SDL_DestroyWindow"),
                read_pixels: symbol(library, "SDL_RenderReadPixels"),
                convert_surface: symbol(library, "SDL_ConvertSurface"),
                destroy_surface: symbol(library, "SDL_DestroySurface"),
            })
        }
    }

    fn color(&self, (red, green, blue): (u8, u8, u8)) {
        unsafe { (self.set_color)(self.renderer, red, green, blue, 255) };
    }

    fn rect(&self, area: [f32; 4], colour: (u8, u8, u8), filled: bool) {
        self.color(colour);
        unsafe {
            if filled {
                (self.fill_rect)(self.renderer, area.as_ptr());
            } else {
                (self.outline)(self.renderer, area.as_ptr());
            }
        }
    }

    /// Draws `text` in `font`, its top left at (`x`, `y`): one filled rectangle for each run of
    /// lit pixels (`recomp_host::font`), which has Latin-1, so accents show.
    fn write_in(&self, font: &font::Font, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        let fill = |rectangles: &[[f32; 4]], colour: (u8, u8, u8)| {
            if !rectangles.is_empty() {
                self.color(colour);
                unsafe { (self.fill_rects)(self.renderer, rectangles.as_ptr(), rectangles.len() as c_int) };
            }
        };
        if theme().style == Style::Rust {
            // A dark shadow below and right of the letters, so light text reads
            // on every panel and on the sky (user, 2026-11-29: hard to read).
            fill(&font.rectangles(x + 1.0, y + 1.0, text), (0, 0, 0));
        }
        fill(&font.rectangles(x, y, text), colour);
    }

    /// Writes in the usual font, 8 by 16: the title and the Start and Quit buttons.
    fn write(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_in(&font::NORMAL, x, y, text, colour);
    }

    /// Writes in the small font, 6 by 12.
    fn write_small(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_in(&font::SMALL, x, y, text, colour);
    }

    /// A line of the folder's state, in the small font; of one longer than fits, its end.
    fn write_whole(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_small(x, y, &shorten_to(text, SMALL_LONGEST), colour);
    }

    /// A row's text, which is smaller than the title's and the buttons'.
    fn write_row(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_in(&font::ROW, x, y, text, colour);
    }

    /// A row's value, against its right edge.
    fn write_right(&self, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_row(WIDTH - MARGIN - 4.0 - font::ROW.text_width(text), y, text, colour);
    }

    fn close(self) {
        unsafe {
            (self.destroy_renderer)(self.renderer);
            (self.destroy_window)(self.window);
        }
    }
}


/// How the launcher looks, from the game's `launcherTheme` (port.json): every
/// port gets one in the look of its game, drawn here in code, with no art of
/// the game's. `style=plain` is flat panels; `style=metal` is riveted metal
/// plates with bevelled edges and a striped header, for games with metal
/// menus such as Z; `style=leather` is dark crackled leather in a bevelled
/// metal frame, the title on a metal plaque and the rows as rimmed buttons
/// with a light at their left, lit on the chosen one, as in Incubation's
/// menus. Colours are six hex digits: `background`, `panel`, `selected`,
/// `border` (also the accent: the header stripes, the frame and the chosen
/// row's rim), `text`, `value`, `good` (also the lit light), `bad`, `dim` and
/// `warning` (the warning lines at the bottom; yellow unless set).
#[derive(Clone, Copy)]
pub struct Theme {
    pub style: Style,
    pub background: (u8, u8, u8),
    pub panel: (u8, u8, u8),
    pub selected: (u8, u8, u8),
    pub border: (u8, u8, u8),
    pub text: (u8, u8, u8),
    pub value: (u8, u8, u8),
    pub good: (u8, u8, u8),
    pub bad: (u8, u8, u8),
    pub dim: (u8, u8, u8),
    /// The warning lines at the bottom, such as files there twice.
    pub warning: (u8, u8, u8),
}

/// The launcher's drawing styles (see `Theme`).
#[derive(Clone, Copy, PartialEq)]
pub enum Style {
    Plain,
    Metal,
    Leather,
    /// FAKK 2's menus: a fiery sky, a rusty stone box in a copper frame.
    Rust,
}

impl Theme {
    const PLAIN: Theme = Theme {
        style: Style::Plain,
        background: (14, 18, 16),
        panel: (26, 34, 30),
        selected: (46, 92, 64),
        border: (90, 150, 110),
        text: (225, 230, 220),
        value: (235, 205, 110),
        good: (110, 225, 120),
        bad: (245, 105, 90),
        dim: (120, 130, 125),
        warning: (240, 200, 70),
    };

    /// `name=value` pairs split by `;`; what's missing keeps the plain look.
    pub fn parse(text: &str) -> Theme {
        let mut theme = Theme::PLAIN;
        for pair in text.split(';') {
            let Some((name, value)) = pair.split_once('=') else { continue };
            let value = value.trim().trim_start_matches('#');
            let colour = (value.len() == 6)
                .then(|| u32::from_str_radix(value, 16).ok())
                .flatten()
                .map(|rgb| ((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8));
            match (name.trim(), colour) {
                ("style", _) => {
                    theme.style = match value.to_ascii_lowercase().as_str() {
                        "metal" => Style::Metal,
                        "leather" => Style::Leather,
                        "rust" => Style::Rust,
                        _ => Style::Plain,
                    }
                }
                ("background", Some(c)) => theme.background = c,
                ("panel", Some(c)) => theme.panel = c,
                ("selected", Some(c)) => theme.selected = c,
                ("border", Some(c)) => theme.border = c,
                ("text", Some(c)) => theme.text = c,
                ("value", Some(c)) => theme.value = c,
                ("good", Some(c)) => theme.good = c,
                ("bad", Some(c)) => theme.bad = c,
                ("dim", Some(c)) => theme.dim = c,
                ("warning", Some(c)) => theme.warning = c,
                _ => {}
            }
        }
        theme
    }
}

static THEME: std::sync::OnceLock<Theme> = std::sync::OnceLock::new();

/// The game's theme, set when the launcher opens.
fn theme() -> Theme {
    *THEME.get().unwrap_or(&Theme::PLAIN)
}

/// The `Rust` style's box behind the rows and hints: x, y, width, height.
/// It reaches the window's bottom edge, so the last hint line clears its frame.
const RUST_BOX: [f32; 4] = [4.0, 27.0, WIDTH - 8.0, HEIGHT - 27.0];

/// A colour made lighter (`by` > 0) or darker, for bevelled edges.
fn shade((red, green, blue): (u8, u8, u8), by: i32) -> (u8, u8, u8) {
    let step = |c: u8| (c as i32 + by).clamp(0, 255) as u8;
    (step(red), step(green), step(blue))
}

impl Sdl {
    fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, colour: (u8, u8, u8)) {
        self.rect([x1.min(x2), y1.min(y2), (x2 - x1).abs() + 1.0, (y2 - y1).abs() + 1.0], colour, true);
    }

    /// FAKK 2's menu sky, row by row: deep red at the top, orange, yellow,
    /// pale cream, then the teal of the sea at the bottom, with streaks of
    /// cloud from a fixed sequence (every frame looks the same).
    fn sky(&self) {
        const STOPS: [(f32, (u8, u8, u8)); 7] = [
            (0.0, (176, 36, 16)),
            (0.22, (222, 86, 26)),
            (0.45, (238, 170, 52)),
            (0.62, (244, 214, 140)),
            (0.76, (232, 228, 206)),
            (0.88, (96, 172, 176)),
            (1.0, (24, 96, 118)),
        ];
        let at = |t: f32| {
            let upper = STOPS.iter().position(|(stop, _)| *stop >= t).unwrap_or(STOPS.len() - 1).max(1);
            let ((a, from), (b, to)) = (STOPS[upper - 1], STOPS[upper]);
            let k = ((t - a) / (b - a).max(0.001)).clamp(0.0, 1.0);
            let mix = |p: u8, q: u8| (p as f32 + (q as f32 - p as f32) * k).round() as u8;
            (mix(from.0, to.0), mix(from.1, to.1), mix(from.2, to.2))
        };
        for row in 0..HEIGHT as i32 {
            self.rect([0.0, row as f32, WIDTH, 1.0], at(row as f32 / (HEIGHT - 1.0)), true);
        }
        let mut seed: u32 = 0x0fa6_2c0d;
        let mut next = |range: u32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) % range.max(1)
        };
        for _ in 0..220 {
            let (x, y) = (next(WIDTH as u32) as f32, next(HEIGHT as u32) as f32);
            let by = next(31) as i32 - 15;
            self.rect([x, y, 6.0 + next(26) as f32, 1.0], shade(at(y / HEIGHT), by), true);
        }
    }

    /// The menus' box: rust-brown stone in a bevelled copper frame,
    /// as "VIDEO" and "AUDIO" sit in. It holds the
    /// rows and the hints; the sky shows above and at the sides.
    fn rust_box(&self) {
        let theme = theme();
        let [x, y, w, h] = RUST_BOX;
        // Plain fill: the random stone speckles read as pixel errors (user, 2026-11-27).
        self.rect(RUST_BOX, theme.background, true);
        // The frame: a copper bar lit at the top and left. No inner lines:
        // they ran through the hint text at the box's edges (user, 2026-11-27).
        let copper = shade(theme.border, -70);
        const BAR: f32 = 3.0;
        for bar in [[x, y, w, BAR], [x, y + h - BAR, w, BAR], [x, y, BAR, h], [x + w - BAR, y, BAR, h]] {
            self.rect(bar, copper, true);
        }
        self.line(x, y, x + w - 1.0, y, shade(copper, 60));
        self.line(x, y, x, y + h - 1.0, shade(copper, 45));
        self.line(x, y + h - 1.0, x + w - 1.0, y + h - 1.0, shade(copper, -45));
        self.line(x + w - 1.0, y, x + w - 1.0, y + h - 1.0, shade(copper, -45));
        // A rivet in each corner of the bar.
        for (rx, ry) in [(x + 1.0, y + 1.0), (x + w - 3.0, y + 1.0), (x + 1.0, y + h - 3.0), (x + w - 3.0, y + h - 3.0)] {
            self.rect([rx, ry, 2.0, 2.0], shade(theme.border, 30), true);
        }
    }

    /// The box's roof: slanted sides that run straight into the box's side
    /// bars, with the box's fill and the same copper bar, so box and roof
    /// read as one piece (user, 2026-11-27: the lighter tab with a seam
    /// looked cheap). It covers the box's top bar.
    fn rust_tab(&self, _left: f32, _width: f32) {
        let theme = theme();
        let [bx, by, bw, _] = RUST_BOX;
        const BAR: f32 = 3.0;
        let top = 5.0;
        let rows = (by + BAR - top) as i32;
        let slant = (by - top) as f32;
        let copper = shade(theme.border, -70);
        for row in 0..rows {
            let indent = (slant - row as f32).max(0.0);
            let (from, to) = (bx + indent, bx + bw - indent);
            let y = top + row as f32;
            self.rect([from, y, to - from, 1.0], theme.background, true);
            // The copper bar along each slant, as wide as the box's side bars.
            self.rect([from, y, BAR, 1.0], copper, true);
            self.rect([to - BAR, y, BAR, 1.0], copper, true);
            self.rect([from, y, 1.0, 1.0], shade(copper, 45), true);
            self.rect([to - 1.0, y, 1.0, 1.0], shade(copper, -45), true);
        }
        // The top bar, lit like the box's.
        let (x, w) = (bx + slant, bw - 2.0 * slant);
        self.rect([x, top, w, BAR], copper, true);
        self.line(x, top, x + w - 1.0, top, shade(copper, 60));
        for rx in [x + 1.0, x + w - 3.0] {
            self.rect([rx, top + 1.0, 2.0, 2.0], shade(theme.border, 30), true);
        }
    }

    /// A rivet: a bright dot with a shadow, at its top left.
    fn rivet(&self, x: f32, y: f32) {
        let base = theme().panel;
        self.rect([x + 1.0, y + 1.0, 2.0, 2.0], shade(base, -40), true);
        self.rect([x, y, 2.0, 2.0], shade(base, 70), true);
    }

    /// The screen behind everything: flat, or metal plates with seams and rivets.
    fn background(&self) {
        let theme = theme();
        self.rect([0.0, 0.0, WIDTH, HEIGHT], theme.background, true);
        if theme.style == Style::Leather {
            self.leather();
            return;
        }
        if theme.style == Style::Rust {
            self.sky();
            self.rust_box();
            return;
        }
        if theme.style != Style::Metal {
            return;
        }
        // Plates 80 pixels square, their seams a dark line over a light one.
        let mut y = 0.0;
        while y < HEIGHT {
            self.line(0.0, y, WIDTH, y, shade(theme.background, -12));
            self.line(0.0, y + 1.0, WIDTH, y + 1.0, shade(theme.background, 14));
            y += 80.0;
        }
        let mut x = 0.0;
        while x < WIDTH {
            self.line(x, 0.0, x, HEIGHT, shade(theme.background, -12));
            self.line(x + 1.0, 0.0, x + 1.0, HEIGHT, shade(theme.background, 14));
            x += 80.0;
        }
    }

    /// Dark crackled leather in a bevelled metal frame with rivets, as behind
    /// Incubation's menus. The cracks are short dark lines with a lighter edge
    /// beside them, from a fixed sequence, so every frame looks the same.
    fn leather(&self) {
        let theme = theme();
        let mut seed: u32 = 0x1234_5678;
        let mut next = |range: u32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) % range.max(1)
        };
        for _ in 0..1500 {
            let (mut x, mut y) = (next(WIDTH as u32) as f32, next(HEIGHT as u32) as f32);
            // A crack wanders a few pixels in one general direction.
            let (dx, dy) = ([-1.0, 1.0][next(2) as usize], [-1.0, 0.0, 1.0][next(3) as usize]);
            for _ in 0..(3 + next(7)) {
                self.rect([x, y, 1.0, 1.0], shade(theme.background, -14), true);
                self.rect([x, y + 1.0, 1.0, 1.0], shade(theme.background, 11), true);
                x += dx;
                y += if next(3) == 0 { dy } else { 0.0 };
            }
        }
        // The frame: four bevelled metal bars, lit at the top and left.
        const FRAME: f32 = 6.0;
        let metal = shade(theme.border, -75);
        for bar in [[0.0, 0.0, WIDTH, FRAME], [0.0, HEIGHT - FRAME, WIDTH, FRAME], [0.0, 0.0, FRAME, HEIGHT], [WIDTH - FRAME, 0.0, FRAME, HEIGHT]] {
            self.rect(bar, metal, true);
        }
        self.line(0.0, 0.0, WIDTH - 1.0, 0.0, shade(metal, 50));
        self.line(0.0, 0.0, 0.0, HEIGHT - 1.0, shade(metal, 35));
        self.line(FRAME, HEIGHT - FRAME, WIDTH - FRAME, HEIGHT - FRAME, shade(metal, 35));
        self.line(WIDTH - FRAME, FRAME, WIDTH - FRAME, HEIGHT - FRAME, shade(metal, 35));
        self.line(0.0, HEIGHT - 1.0, WIDTH - 1.0, HEIGHT - 1.0, shade(metal, -40));
        self.line(WIDTH - 1.0, 0.0, WIDTH - 1.0, HEIGHT - 1.0, shade(metal, -40));
        self.line(FRAME - 1.0, FRAME - 1.0, WIDTH - FRAME, FRAME - 1.0, shade(metal, -45));
        self.line(FRAME - 1.0, FRAME - 1.0, FRAME - 1.0, HEIGHT - FRAME, shade(metal, -45));
        for (x, y) in [(2.0, 2.0), (WIDTH - 4.0, 2.0), (2.0, HEIGHT - 4.0), (WIDTH - 4.0, HEIGHT - 4.0), (WIDTH / 2.0 - 1.0, HEIGHT - 4.0), (2.0, HEIGHT / 2.0), (WIDTH - 4.0, HEIGHT / 2.0)] {
            self.rect([x + 1.0, y + 1.0, 2.0, 2.0], shade(metal, -50), true);
            self.rect([x, y, 2.0, 2.0], shade(metal, 70), true);
        }
    }

    /// A row's light, left of it in the margin: lit on the chosen row, as the
    /// lights on Incubation's menu buttons.
    fn light(&self, x: f32, y: f32, lit: bool) {
        let theme = theme();
        let colour = if lit { theme.good } else { shade(theme.good, -130) };
        // A round light in a dark metal socket, 4 pixels across.
        self.rect([x, y - 1.0, 4.0, 6.0], shade(theme.border, -95), true);
        self.rect([x - 1.0, y, 6.0, 4.0], shade(theme.border, -95), true);
        self.rect([x + 1.0, y, 2.0, 4.0], colour, true);
        self.rect([x, y + 1.0, 4.0, 2.0], colour, true);
        if lit {
            self.rect([x + 1.0, y + 1.0, 1.0, 1.0], shade(colour, 90), true);
        }
    }

    /// The title's band at the top: plain text, or a metal bar with hazard
    /// stripes at both ends and the accent along its bottom.
    /// The line reads `TITLE - RUST - version` in every port.
    fn header(&self, title: &str, version: &str) {
        let theme = theme();
        let rest = format!(" - RUST - {version}");
        let header_font = header_font(title, version);
        let width = header_font.text_width(title) + header_font.text_width(&rest);
        let left = (WIDTH - width) / 2.0;
        if theme.style == Style::Leather {
            // A dark metal plaque just wider than the title, as "Main Menu" sits on.
            let plaque = [(left - 10.0).max(8.0), 8.0, (width + 20.0).min(WIDTH - 16.0), 20.0];
            self.plate(plaque, shade(theme.panel, -6));
            self.rect([plaque[0] - 1.0, plaque[1] - 1.0, plaque[2] + 2.0, plaque[3] + 2.0], shade(theme.border, -20), false);
        }
        if theme.style == Style::Rust {
            self.rust_tab(left, width);
        }
        if theme.style == Style::Metal {
            let bar = [0.0, 4.0, WIDTH, 22.0];
            self.plate(bar, theme.panel);
            self.line(0.0, 25.0, WIDTH, 25.0, theme.border);
            // Diagonal stripes in the accent colour, up to 30 pixels at each
            // end, shorter when a long title needs the room.
            let reach = (left - 6.0).clamp(0.0, 30.0);
            for (left, right) in [(2.0f32, 2.0 + reach), (WIDTH - 2.0 - reach, WIDTH - 2.0)] {
                let mut x = left;
                while x < right {
                    for step in 0..18 {
                        let (px, py) = (x + step as f32 * 0.5, 23.0 - step as f32);
                        if px < right {
                            self.rect([px, py, 3.0, 1.0], theme.border, true);
                        }
                    }
                    x += 8.0;
                }
            }
        }
        // Centred on the line the plaques share, whichever size.
        let middle = match theme.style {
            Style::Leather => 18.0,
            Style::Metal => 15.0,
            // On the box's roof (`rust_tab`), which runs from y = 5 to the box's top bar.
            Style::Rust => 17.0,
            Style::Plain => HEADER_MIDDLE,
        };
        let top = middle - header_font.height / 2.0;
        self.write_in(header_font, left, top, title, theme.value);
        self.write_in(header_font, left + header_font.text_width(title), top, &rest, theme.dim);
    }

    /// A raised metal plate: lit at the top and left, shadowed at the other
    /// sides, with a rivet in each corner when it's tall enough.
    fn plate(&self, [x, y, w, h]: [f32; 4], colour: (u8, u8, u8)) {
        self.rect([x, y, w, h], colour, true);
        self.line(x, y, x + w - 1.0, y, shade(colour, 45));
        self.line(x, y, x, y + h - 1.0, shade(colour, 30));
        self.line(x, y + h - 1.0, x + w - 1.0, y + h - 1.0, shade(colour, -35));
        self.line(x + w - 1.0, y, x + w - 1.0, y + h - 1.0, shade(colour, -35));
        // Rows are too low for rivets beside their text.
        if h >= 20.0 {
            for (rx, ry) in [(x + 3.0, y + 3.0), (x + w - 5.0, y + 3.0), (x + 3.0, y + h - 5.0), (x + w - 5.0, y + h - 5.0)] {
                self.rivet(rx, ry);
            }
        }
    }

    /// A row's panel, the chosen one in the chosen colour and framed.
    fn panel(&self, area: [f32; 4], chosen: bool) {
        self.panel_with(area, chosen, true);
    }

    /// `panel`, with or without the light left of a leather row: the tabs and the folder's
    /// information aren't rows.
    fn panel_with(&self, area: [f32; 4], chosen: bool, lit_light: bool) {
        let theme = theme();
        let colour = if chosen { theme.selected } else { theme.panel };
        if theme.style == Style::Leather {
            // A dark button with a metal rim, lit at the top, and a light at its left.
            let [x, y, w, h] = area;
            self.rect(area, colour, true);
            let rim = if chosen { theme.border } else { shade(theme.border, -60) };
            self.rect(area, rim, false);
            self.line(x + 1.0, y + 1.0, x + w - 2.0, y + 1.0, shade(colour, 22));
            self.line(x + 1.0, y + h - 2.0, x + w - 2.0, y + h - 2.0, shade(colour, -14));
            // Rounded ends: the corner pixels show the leather behind.
            for (cx, cy) in [(x, y), (x + w - 1.0, y), (x, y + h - 1.0), (x + w - 1.0, y + h - 1.0)] {
                self.rect([cx, cy, 1.0, 1.0], theme.background, true);
            }
            if lit_light {
                self.light(x - 7.0, y + (h - 4.0) / 2.0, chosen);
            }
            return;
        }
        if theme.style == Style::Rust {
            // A rust-brown plate lit at the top, in a dark copper rim: the
            // chosen one bright copper, as the game's chosen widgets glow.
            let [x, y, w, h] = area;
            self.rect(area, colour, true);
            self.line(x + 1.0, y + 1.0, x + w - 2.0, y + 1.0, shade(colour, 30));
            self.line(x + 1.0, y + h - 2.0, x + w - 2.0, y + h - 2.0, shade(colour, -22));
            let rim = if chosen { theme.border } else { shade(theme.border, -85) };
            self.rect(area, rim, false);
            if chosen {
                self.rect([x - 1.0, y - 1.0, w + 2.0, h + 2.0], shade(theme.border, -50), false);
            }
            return;
        }
        if theme.style == Style::Metal {
            self.plate(area, colour);
            if chosen {
                self.rect([area[0] - 1.0, area[1] - 1.0, area[2] + 2.0, area[3] + 2.0], theme.border, false);
            }
        } else {
            self.rect(area, colour, true);
            if chosen {
                self.rect(area, theme.border, false);
            }
        }
    }
}

/// The status of the game's CD, picked as the game (`loader::from_cd`), with the patch
/// picked for it: `None` for a place that isn't the CD. Read once per place, patch and
/// place the port's files are kept (where an install is looked for), since it reads the
/// CD's setup.
fn cd_status(game: &Game, folder: &str, patch: &str) -> Option<(String, bool)> {
    static KNOWN: Mutex<Option<(String, String, bool, Option<(String, bool)>)>> = Mutex::new(None);
    let mut known = KNOWN.lock().unwrap();
    if let Some((place, with, home, status)) = known.as_ref() {
        if place == folder && with == patch && *home == xdg_on() {
            return status.clone();
        }
    }
    let status = loader::from_cd(game, folder, patch).map(|state| match state {
        loader::FromCd::Installed(_) => (format!("Found: {}, installed", loader::version_in(game).unwrap_or("CD")), true),
        loader::FromCd::Ready { needs_patch: false } if patch.is_empty() => (CD_READY.to_string(), true),
        loader::FromCd::Ready { needs_patch: false } => (CD_READY_PATCHED.to_string(), true),
        loader::FromCd::Ready { needs_patch: true } => (CD_NEEDS_PATCH.to_string(), false),
        loader::FromCd::Problem(problem) => {
            note(&format!("the CD can't be used: {problem}"));
            (CD_PROBLEM.to_string(), false)
        }
        loader::FromCd::BadPatch(problem) => {
            note(&format!("the patch can't be used: {problem}"));
            (CD_BAD_PATCH.to_string(), false)
        }
    });
    *known = Some((folder.to_string(), patch.to_string(), xdg_on(), status.clone()));
    status
}

/// The CD row's states (a test checks they fit).
const CD_READY: &str = "CD found: installed at start";
const CD_READY_PATCHED: &str = "CD + patch: installed at start";
const CD_NEEDS_PATCH: &str = "CD found, needs patch 1.02";
const CD_PROBLEM: &str = "CD can't be used";
const CD_BAD_PATCH: &str = "That file isn't patch 1.02 (UK/US)";
/// The warning lines while the CD waits for the patch.
const PATCH_WARNING: [&str; 2] = ["Needs patch 1.02, UK or US. UK:", super::cd_install::DOWNLOAD];

/// The warning lines for the game's CD: where to get the patch, while it's needed.
fn cd_warning(status: &(String, bool)) -> Option<[String; 2]> {
    (status.0 == CD_NEEDS_PATCH).then(|| PATCH_WARNING.map(str::to_string))
}

/// The folder's state, in a line short enough for the screen.
fn folder_status(game: &Game, folder: &str, patch: &str) -> (String, bool) {
    if loader::check_files(game, folder).is_err() {
        if let Some(status) = cd_status(game, folder, patch) {
            return status;
        }
    }
    if disc::is_image(std::path::Path::new(folder)) {
        return match loader::check_image(game, std::path::Path::new(folder)) {
            Ok(_) => match loader::version_in(game) {
                Some(name) => (format!("Found: {name}, disc image"), true),
                None => ("Disc image found, unpacked at start".to_string(), true),
            },
            Err(problem) => {
                note(&format!("the disc image can't be used: {problem}"));
                (IMAGE_PROBLEM.to_string(), false)
            }
        };
    }
    match loader::check_files(game, folder) {
        Ok(()) => {
            let disc = if disc::is_writable(std::path::Path::new(folder)) { "" } else { ", on disc" };
            match loader::version_in(game) {
                Some(name) => (format!("Found: {name}{disc}"), true),
                None if disc.is_empty() => ("Game files found".to_string(), true),
                None => ("Game found on disc, copied at start".to_string(), true),
            }
        }
        Err(text) => {
            let problem = text.lines().find(|line| line.starts_with("Missing") || line.starts_with("From a different")).unwrap_or("Game files not found");
            // A long list doesn't fit, and names a wrong folder better than any file does.
            let files = problem.split_once(": ").map_or(0, |(_, list)| list.split(", ").count());
            let short = match problem {
                _ if files <= 2 && problem.len() <= LONGEST_TEXT => problem,
                _ if problem.starts_with("Missing") => "Game files are missing",
                _ => "Game files are from a different version",
            };
            (short.to_string(), false)
        }
    }
}

/// The folder row's line for a problem that takes the message page to tell.
const IMAGE_PROBLEM: &str = "Disc image can't be used";
const INSTALL_FAILED: &str = "Installing from the CD failed";
const UNPACK_FAILED: &str = "Unpacking the disc failed";
const COPY_FAILED: &str = "Copying from the disc failed";
/// The folder page's hint while the game files can't be used.
const PROBLEM_HINT: &str = "Start game shows the full message";

/// Everything there is to say about game files that can't be used, which the folder row's
/// one line only sums up. Read when it's shown, since it reads the disc again.
fn problem_text(game: &Game, folder: &str, patch: &str) -> Option<String> {
    let files = loader::check_files(game, folder).err()?;
    if let Some(state) = loader::from_cd(game, folder, patch) {
        return match state {
            loader::FromCd::Problem(problem) => Some(format!("The CD can't be used:\n{problem}")),
            loader::FromCd::BadPatch(problem) => Some(format!("The patch can't be used:\n{problem}")),
            loader::FromCd::Ready { needs_patch: true } => Some(format!("This CD needs patch 1.02, UK or US. Add it with the row \"{PATCH_LABEL}\". The UK one:\n{}", super::cd_install::DOWNLOAD)),
            _ => None,
        };
    }
    let path = std::path::Path::new(folder);
    if disc::is_image(path) {
        return loader::check_image(game, path).err().map(|problem| format!("{folder}\n\n{problem}"));
    }
    Some(files)
}

/// A message broken into lines of at most `width` characters: at spaces, and a longer word,
/// such as a path, after its last separator that fits.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line: Vec<char> = Vec::new();
        for word in paragraph.split_whitespace() {
            let mut word: Vec<char> = word.chars().collect();
            if !line.is_empty() && line.len() + 1 + word.len() > width {
                lines.push(line.iter().collect());
                line.clear();
            }
            while word.len() > width {
                let cut = word[..width].iter().rposition(|c| matches!(c, '/' | '\\')).map_or(width, |at| at + 1);
                lines.push(word[..cut].iter().collect());
                word.drain(..cut);
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.extend(word);
        }
        lines.push(line.iter().collect());
    }
    lines
}

/// The message page's panel, and its text in the small font.
const MESSAGE_PANEL: [f32; 4] = [MARGIN, 30.0, WIDTH - 2.0 * MARGIN, 174.0];
const MESSAGE_TOP: f32 = 50.0;
const MESSAGE_PITCH: f32 = 8.0;
const MESSAGE_LINES: usize = 19;
/// The page's two buttons, under the panel, and their places in `MESSAGE_BUTTONS`.
const MESSAGE_BUTTONS: [[f32; 4]; 2] = [[54.0, 207.0, 144.0, 15.0], [206.0, 207.0, 60.0, 15.0]];
const COPY: usize = 0;
const BACK: usize = 1;
const COPY_LABEL: &str = "Copy to clipboard";
const COPIED_LABEL: &str = "Copied";
const COPY_FAILED_LABEL: &str = "Copy failed";

fn message_lines(text: &str) -> Vec<String> {
    wrap(&format!("{}\n\nThis is also in {}.log.", text.trim_end(), program_name()), SMALL_LONGEST)
}

/// The page's button at a place on the screen.
fn button_at(x: f32, y: f32) -> Option<usize> {
    MESSAGE_BUTTONS.iter().position(|[left, top, width, height]| (*left..left + width).contains(&x) && (*top..top + height).contains(&y))
}

/// What *Copy to clipboard* puts there: the message with the game and version it's from,
/// to be pasted into a report.
fn report(game: &Game, title: &str, message: &str) -> String {
    format!("{} {}: {title}\n\n{}\n", game.title, game.version, message.trim_end())
}

fn copy_message(sdl: &Sdl, game: &Game, title: &str, message: &str) -> bool {
    let copied = CString::new(report(game, title, message).replace('\0', "")).is_ok_and(|text| unsafe { (sdl.set_clipboard)(text.as_ptr()) });
    if copied {
        note("message copied to the clipboard");
    } else {
        note(&format!("the message couldn't be copied: {}", sdl_error()));
    }
    copied
}

/// `copied` is how the last copy went, shown on its button.
fn draw_message(sdl: &Sdl, game: &Game, title: &str, lines: &[String], first: usize, selected: usize, copied: Option<bool>) {
    sdl.background();
    sdl.header(&game.title.to_uppercase(), game.version);
    sdl.panel(MESSAGE_PANEL, false);
    let left = MARGIN + 4.0;
    sdl.write(left, MESSAGE_PANEL[1] + 6.0, title, theme().bad);
    for (index, line) in lines.iter().skip(first).take(MESSAGE_LINES).enumerate() {
        sdl.write_small(left, MESSAGE_TOP + index as f32 * MESSAGE_PITCH, line, theme().text);
    }
    let copy = match copied {
        None => COPY_LABEL,
        Some(true) => COPIED_LABEL,
        Some(false) => COPY_FAILED_LABEL,
    };
    for (index, label) in [copy, "Back"].into_iter().enumerate() {
        let [x, y, width, height] = MESSAGE_BUTTONS[index];
        sdl.panel(MESSAGE_BUTTONS[index], index == selected);
        sdl.write_row(x + (width - font::ROW.text_width(label)) / 2.0, y + (height - font::ROW.height) / 2.0, label, theme().text);
    }
    let hint = if lines.len() > MESSAGE_LINES { "C or X: copy   Up/Down: more   Esc/B: back" } else { "C or X: copy   Esc/B: back" };
    sdl.write_small((WIDTH - font::SMALL.text_width(hint)) / 2.0, HEIGHT - 14.0, hint, theme().dim);
    if !TAKING_PICTURE.load(std::sync::atomic::Ordering::Relaxed) {
        unsafe { (sdl.present)(sdl.renderer) };
    }
}

/// Shows a whole message, wrapped and scrolled, until the player leaves it. True when
/// the window was closed instead.
fn message_page(sdl: &Sdl, game: &Game, title: &str, message: &str) -> bool {
    note(&format!("showing {title:?}: {message}"));
    let lines = message_lines(message);
    let last = lines.len().saturating_sub(MESSAGE_LINES) as i32;
    let mut first = 0;
    // Back is chosen, so that Enter or A leaves the page at once.
    let mut selected = BACK;
    let mut copied = None;
    let mut event = Event([0; 128]);
    loop {
        while unsafe { (sdl.poll)(&mut event) } {
            unsafe { (sdl.convert)(sdl.renderer, &mut event) };
            let mut press = None;
            let step = match event.u32_at(0) {
                EVENT_QUIT => return true,
                EVENT_KEY_DOWN => match event.u32_at(28) {
                    KEY_UP => -1,
                    KEY_DOWN => 1,
                    KEY_LEFT => {
                        selected = COPY;
                        0
                    }
                    KEY_RIGHT => {
                        selected = BACK;
                        0
                    }
                    KEY_RETURN | KEY_SPACE => {
                        press = Some(selected);
                        0
                    }
                    KEY_C => {
                        press = Some(COPY);
                        0
                    }
                    KEY_ESCAPE => return false,
                    _ => 0,
                },
                EVENT_GAMEPAD_ADDED => {
                    unsafe { (sdl.open_gamepad)(event.u32_at(16)) };
                    0
                }
                EVENT_GAMEPAD_BUTTON_DOWN => match event.0[20] {
                    BUTTON_UP => -1,
                    BUTTON_DOWN => 1,
                    BUTTON_LEFT => {
                        selected = COPY;
                        0
                    }
                    BUTTON_RIGHT => {
                        selected = BACK;
                        0
                    }
                    BUTTON_SOUTH => {
                        press = Some(selected);
                        0
                    }
                    BUTTON_WEST => {
                        press = Some(COPY);
                        0
                    }
                    BUTTON_EAST | BUTTON_START => return false,
                    _ => 0,
                },
                kind @ (EVENT_MOUSE_MOTION | EVENT_MOUSE_BUTTON_DOWN) => {
                    if let Some(button) = button_at(event.f32_at(28), event.f32_at(32)) {
                        selected = button;
                        press = (kind == EVENT_MOUSE_BUTTON_DOWN).then_some(button);
                    }
                    0
                }
                // The wheel's y is at 28: up is positive.
                EVENT_MOUSE_WHEEL if event.f32_at(28) > 0.0 => -3,
                EVENT_MOUSE_WHEEL if event.f32_at(28) < 0.0 => 3,
                // A file dropped here is taken as on the folder page.
                EVENT_DROP_FILE => {
                    take_drop(&event);
                    return false;
                }
                _ => 0,
            };
            match press {
                Some(BACK) => return false,
                Some(_) => copied = Some(copy_message(sdl, game, title, message)),
                None => {}
            }
            first = (first + step).clamp(0, last);
        }
        draw_message(sdl, game, title, &lines, first as usize, selected, copied);
        unsafe { (sdl.delay)(FRAME_MILLISECONDS) };
    }
}

/// Remembers a file or folder dropped onto the window.
fn take_drop(event: &Event) {
    let pointer = usize::from_le_bytes(event.0[40..48].try_into().unwrap()) as *const c_char;
    if !pointer.is_null() {
        let dropped = unsafe { CStr::from_ptr(pointer) }.to_string_lossy().into_owned();
        *PICKED.lock().unwrap() = Some(dropped);
    }
}

/// The name of the disc the Language row's choices come from, in two lines of the small
/// font: beside the row's value there's room for a few characters of it. A name too long
/// for the two lines loses its start.
fn disc_lines(disc: &str) -> [String; 2] {
    const BEFORE: &str = "Languages from ";
    let name = std::path::Path::new(disc).file_name().map_or(disc.to_string(), |name| name.to_string_lossy().into_owned());
    let text = format!("{BEFORE}{}", shorten_to(&name, 2 * SMALL_LONGEST - BEFORE.len()));
    // Broken at the spaces if two lines do it that way, else where the first is full.
    let mut lines = wrap(&text, SMALL_LONGEST);
    if lines.len() > 2 {
        lines = text.chars().collect::<Vec<_>>().chunks(SMALL_LONGEST).map(|line| line.iter().collect()).collect();
    }
    lines.resize(2, String::new());
    [lines[0].clone(), lines[1].clone()]
}

/// Counts names in the game folder that another name in the same folder matches when case is
/// ignored. Windows can't hold both, so copying a patch over the game there replaces the old file,
/// but on Linux both stay, such as a translation's speech beside the original's, and the game
/// gets either one.
fn case_duplicates(folder: &str) -> usize {
    let mut count = 0;
    let mut folders = vec![std::path::PathBuf::from(folder)];
    while let Some(path) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&path) else { continue };
        let mut names = Vec::new();
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                folders.push(entry.path());
            }
            names.push(entry.file_name().to_string_lossy().to_lowercase());
        }
        names.sort();
        let all = names.len();
        names.dedup();
        if names.len() < all {
            eprintln!("launcher: {} has names that differ only in case", path.display());
        }
        count += all - names.len();
    }
    count
}

/// A warning about the folder, in two short lines, when files of a patch sit beside the ones it
/// was meant to replace.
fn folder_warning(folder: &str) -> Option<[String; 2]> {
    match case_duplicates(folder) {
        0 => None,
        1 => Some(["Warning: 1 file is there twice".to_string(), "Patch not copied over the old one?".to_string()]),
        count => Some([format!("Warning: {count} files are there twice"), "Patch not copied over the old ones?".to_string()]),
    }
}

/// The end of a text, at most `longest` characters, with "..." for the rest.
fn shorten_to(text: &str, longest: usize) -> String {
    let count = text.chars().count();
    if count <= longest {
        return text.to_string();
    }
    let tail: String = text.chars().skip(count - (longest - 3)).collect();
    format!("...{tail}")
}

/// A path in two lines of the small font, broken after a separator. A path too long even for
/// that loses its start, which is the least telling part.
fn path_lines(path: &str) -> [String; 2] {
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= SMALL_LONGEST {
        return [path.to_string(), String::new()];
    }
    let chars = if chars.len() > 2 * SMALL_LONGEST {
        let mut short: Vec<char> = "...".chars().collect();
        short.extend(&chars[chars.len() - (2 * SMALL_LONGEST - 3)..]);
        short
    } else {
        chars
    };
    // The second line takes at most a line's worth; the break goes after the last separator
    // that leaves the first line short enough.
    let earliest = chars.len().saturating_sub(SMALL_LONGEST);
    let split = (earliest..=SMALL_LONGEST.min(chars.len())).rev().find(|&at| at > 0 && matches!(chars[at - 1], '/' | '\\')).unwrap_or(SMALL_LONGEST.min(chars.len()));
    [chars[..split].iter().collect(), chars[split..].iter().collect()]
}

fn absolute(folder: &str) -> String {
    let full = std::fs::canonicalize(folder).map_or(folder.to_string(), |path| path.display().to_string());
    // Windows gives the long-path form, which nobody types.
    full.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(full)
}

/// Where settings and files go is the host crate's (`recomp_host::settings`); these two only
/// log what it says. Called once at the start, before anything is written.
pub(crate) fn choose_folders(game: &Game, arguments: &[String]) {
    if let Err(problem) = recomp_host::settings::choose_folders(game.title, arguments) {
        note(&problem);
    }
}

/// Switches between the XDG folders and the program's (see `recomp_host::settings::set_xdg`).
fn set_xdg(game: &Game, on: bool) {
    if let Err(problem) = recomp_host::settings::set_xdg(game.title, on) {
        note(&problem);
    }
}

/// The saved settings beside the program (or in the XDG settings folder): the program's own
/// file, else the `settings.ini` of earlier builds when it's the launcher's and this game's.
fn read_beside_program(game: &Game) -> Option<String> {
    let path = settings_beside_program()?;
    std::fs::read_to_string(&path).ok().or_else(|| {
        let old = std::fs::read_to_string(path.with_file_name(OLD_SETTINGS_FILE)).ok()?;
        // Every port's launcher wrote that name with that first line. The XDG folder is
        // this game's own; beside the program, the game folder it names tells whose it is.
        let ours = |folder: &str| xdg_on() || folder_status(game, folder, "").1;
        (old.starts_with(SETTINGS_HEADER) && names_folder(&old, ours)).then_some(old)
    })
}

/// Whether saved settings name a game folder that `ours` takes.
fn names_folder(settings: &str, ours: impl Fn(&str) -> bool) -> bool {
    let folder = settings.lines().filter_map(|line| line.split_once('=')).find(|(key, _)| key.trim() == "folder");
    folder.is_some_and(|(_, value)| !value.trim().is_empty() && ours(&saved_folder(value.trim())))
}

/// The game's place as a saved `folder=` means it. Earlier releases, such as Incubation's,
/// wrote the same key, always a folder: a file there means the folder it's in.
fn saved_folder(value: &str) -> String {
    let path = std::path::Path::new(value);
    match path.parent() {
        Some(parent) if path.is_file() && !disc::is_image(path) => parent.display().to_string(),
        _ => value.to_string(),
    }
}

/// SDL's settings folder for the game, used when the program's folder can't be written, and
/// where earlier builds kept their settings.
fn settings_path(game: &Game) -> Option<std::path::PathBuf> {
    settings_path_for(game.title)
}

fn settings_path_for(title: &str) -> Option<std::path::PathBuf> {
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return None;
        }
        let pref_path: unsafe extern "C" fn(*const c_char, *const c_char) -> *mut c_char = symbol(library, "SDL_GetPrefPath");
        let name = folder_names::without_marks(title);
        let (owner, name) = (CString::new(SETTINGS_OWNER).unwrap(), CString::new(name).unwrap_or_default());
        let folder = pref_path(owner.as_ptr(), name.as_ptr());
        if folder.is_null() {
            return None;
        }
        let path = std::path::PathBuf::from(CStr::from_ptr(folder).to_string_lossy().into_owned()).join(USER_SETTINGS_FILE);
        Some(folder_names::settings_file_in_use(path, title))
    }
}

/// Fills in what the last run chose, where the command line didn't say.
fn load(game: &Game, settings: &mut Settings, arguments_gave_folder: bool) {
    let arguments_gave_renderer = std::env::args().any(|argument| argument.starts_with("--renderer="));
    let arguments_gave_language = std::env::args().any(|argument| argument.starts_with("--language="));
    let arguments_gave_vsync = std::env::args().any(|argument| argument.starts_with("--vsync="));
    let beside = read_beside_program(game);
    let Some(text) = beside.or_else(|| settings_path(game).and_then(|path| std::fs::read_to_string(path).ok())) else { return };
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        match key.trim() {
            "folder" if !arguments_gave_folder && !value.trim().is_empty() => settings.folder = saved_folder(value.trim()),
            "scale" => settings.scale = value.trim().parse().unwrap_or(settings.scale).clamp(FIRST_SCALE, LAST_SCALE),
            "fullscreen" => settings.fullscreen = value.trim() == "1",
            "vsync" if !arguments_gave_vsync => settings.vsync = value.trim() != "0",
            "msaa" if !std::env::args().any(|argument| argument.starts_with("--msaa=")) => settings.msaa = recomp_msaa::step(value.trim().parse().unwrap_or(1)),
            "skip_launcher" => settings.skip_launcher = value.trim() == "1",
            name if hotkeys::read_setting(name, value) => {}
            "drawing" if !std::env::args().any(|argument| argument.starts_with("--drawing=")) => settings.processor = value.trim() == "processor",
            "renderer" if !arguments_gave_renderer => settings.renderer = loader::find_choice(game.renderers, value.trim()).unwrap_or(settings.renderer),
            "language" if !arguments_gave_language => settings.language = loader::find_choice(game.languages, value.trim()).unwrap_or(settings.language),
            "language-disc" if !std::env::args().any(|argument| argument.starts_with("--language-disc=")) => settings.language_disc = value.trim().to_string(),
            "language-pack" if !std::env::args().any(|argument| argument.starts_with("--language-pack=")) => settings.language_pack = value.trim().to_uppercase(),
            name => {
                if let Some(index) = game.switches.iter().position(|(switch, _, _)| *switch == name) {
                    settings.switches[index] = value.trim() == "1";
                }
                // `mod.FILE=N` is the value's index; an On/Off row's 0 and 1
                // read as before.
                let file = name.strip_prefix("mod.").unwrap_or_default();
                let arguments: Vec<String> = std::env::args().collect();
                if let Some(index) = game.mods.iter().position(|row| row.file == file) {
                    let row = &game.mods[index];
                    if loader::mod_from_arguments(row, &arguments).is_none() {
                        settings.mods[index] = row.find(value).unwrap_or(row.default);
                    }
                }
            }
        }
    }
}

/// Keeps a choice made in the game for the next start: in the settings file
/// the launcher reads, beside the program or in SDL's settings folder,
/// wherever the last start's settings are.
pub(crate) fn save_setting(title: &str, key: &str, value: &str) {
    let beside = settings_beside_program().filter(|path| path.exists());
    let Some(path) = beside.or_else(|| settings_path_for(title)) else { return };
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| SETTINGS_HEADER.to_string());
    let _ = std::fs::write(&path, with_setting(&text, key, value));
}

/// Keeps a mod's value chosen in the game (`host::set_mod_choice`) for the
/// next start.
pub(crate) fn save_mod_choice(title: &str, file: &str, index: usize) {
    save_setting(title, &format!("mod.{file}"), &index.to_string());
}

fn save(game: &Game, settings: &Settings) {
    let mut text = format!(
        "{SETTINGS_HEADER}folder={}\nscale={}\nfullscreen={}\nvsync={}\nmsaa={}\n",
        absolute(&settings.folder),
        settings.scale,
        settings.fullscreen as u8,
        settings.vsync as u8,
        settings.msaa
    );
    text.push_str(&format!("drawing={}\n", if settings.processor { "processor" } else { "card" }));
    if let Some((_, label)) = game.renderers.get(settings.renderer) {
        text.push_str(&format!("renderer={label}\n"));
    }
    if let Some((_, label)) = game.languages.get(settings.language) {
        text.push_str(&format!("language={label}\n"));
    }
    text.push_str(&format!("language-disc={}\nlanguage-pack={}\n", settings.language_disc, settings.language_pack));
    for ((name, _, _), on) in game.switches.iter().zip(&settings.switches) {
        text.push_str(&format!("{name}={}\n", *on as u8));
    }
    for (row, chosen) in game.mods.iter().zip(&settings.mods) {
        text.push_str(&format!("mod.{}={chosen}\n", row.file));
    }
    text.push_str(&format!("skip_launcher={}\n", settings.skip_launcher as u8));
    text.push_str(&hotkeys::setting_lines());
    // The "Files kept" row moves the settings, and later logs and unpacked discs; this run's
    // log stays where it was opened.
    if settings.xdg != xdg_on() {
        note(&format!("files kept {}", if settings.xdg { "in the XDG folders" } else { "beside the program" }));
        set_xdg(game, settings.xdg);
    }
    // A folder such as Program Files can refuse the write.
    let written = settings_beside_program().is_some_and(|path| std::fs::write(path, &text).is_ok());
    if !written {
        if let Some(path) = settings_path(game) {
            let _ = std::fs::write(path, text);
        }
    }
}

/// Where the tab bar sits: under the header's plaque.
const BAR_TOP: f32 = 29.0;
/// The folder's information, at the top of the main tab: a caption, the path on two lines, and
/// what was found. It's information, not a row.
const INFO_TOP: f32 = BAR_TOP + tabs::BAR_HEIGHT + 4.0;
const INFO_HEIGHT: f32 = 54.0;
const ROW_HEIGHT: f32 = 18.0;
const ROW_GAP: f32 = 2.0;
/// Where a tab's rows start under the bar, and on the main tab under the folder's information.
const ROWS_TOP: f32 = BAR_TOP + tabs::BAR_HEIGHT + 4.0;
const MAIN_ROWS_TOP: f32 = INFO_TOP + INFO_HEIGHT + 4.0;
/// Start and Quit sit in a footer of their own on every tab.
const FOOTER_TOP: f32 = 190.0;
const FOOTER_HEIGHT: f32 = 16.0;
const START_WIDTH: f32 = 188.0;
const FOOTER_GAP: f32 = 8.0;
/// Where the rows must end, above the footer.
const ROWS_BOTTOM: f32 = FOOTER_TOP - 4.0;

/// The mods (files in `mods/`) of the Sound tab, in the order they are shown: the
/// original's sound options under the names of its dialog, then the speakers.
const SOUND_PAGE: [&str; 4] = ["sound", "eax", "a3d", "speakers"];

/// The tabs this game has, in the bar's order. A tab with no rows isn't shown: the main one
/// always has some, and so do Graphics, Sound (the speaker test) and Hotkeys; Advanced only for
/// a game whose mods or files put rows there.
fn tabs(game: &Game, settings: &Settings) -> Vec<Tab> {
    let mut shown = vec![Tab::Main];
    shown.extend([Tab::Graphics, Tab::Sound, Tab::Hotkeys, Tab::Advanced].into_iter().filter(|tab| rows(game, settings, *tab).len() > FOOTER_ROWS));
    shown
}

/// Whether the patch row is offered: for the game's CD whose programs aren't 1.02,
/// and once a patch is picked for it, so it can be changed.
fn offers_patch(game: &Game, settings: &Settings) -> bool {
    let status = cd_status(game, &settings.folder, &settings.patch);
    status.is_some_and(|(text, _)| [CD_NEEDS_PATCH, CD_READY_PATCHED, CD_BAD_PATCH].contains(&text.as_str())) && loader::check_files(game, &settings.folder).is_err()
}

/// Start and Quit, the last rows of every tab.
const FOOTER_ROWS: usize = 2;

/// The rows of a tab, ending with Start and Quit. The Advanced tab holds what the defaults get
/// right for nearly everyone: the mods marked `launcher-advanced`, and where files are kept.
/// The 3D resolution, the renderer and VSync are on Graphics, the original's sound options on
/// Sound, with the speaker test.
fn rows(game: &Game, settings: &Settings, tab: Tab) -> Vec<Row> {
    let mods = |on: Tab| {
        let mut shown: Vec<usize> = (0..game.mods.len()).filter(|index| mod_label(game, *index).1 == on && !game.mods[*index].hidden).collect();
        // The Sound tab's mods in the order of `SOUND_PAGE`.
        shown.sort_by_key(|index| SOUND_PAGE.iter().position(|file| *file == game.mods[*index].file));
        shown.into_iter().map(Row::Mod)
    };
    let switches = |on: Tab| (0..game.switches.len()).filter(move |index| switch_label(game, *index).1 == on).map(Row::Switch);
    // Only rows that change something: the 3D resolution is Glide's, so only a game that draws
    // with it gets the row.
    let glide = game.renderers.iter().any(|(_, label)| label.eq_ignore_ascii_case("Glide"));
    let mut rows = Vec::new();
    match tab {
        Tab::Main => {
            rows.extend([Row::Folder, Row::File]);
            if offers_patch(game, settings) {
                rows.push(Row::Patch);
            }
            if game.languages.len() > 1 {
                rows.push(Row::Language);
            }
            // FAKK 2's languages are packs on its CD (`language_pack`).
            rows.push(Row::LanguagePack);
            rows.extend(switches(tab));
            rows.extend(mods(tab));
        }
        Tab::Graphics => {
            if glide {
                rows.extend([Row::Scale, Row::Drawing]);
            }
            rows.extend([Row::Display, Row::Msaa]);
            // FAKK 2 draws with OpenGL on the graphics card, where textures can be filtered.
            if game.renderers.len() > 1 {
                rows.push(Row::Renderer);
            }
            rows.push(Row::Vsync);
            rows.extend(switches(tab));
            rows.extend(mods(tab));
        }
        Tab::Sound => {
            rows.extend(switches(tab));
            rows.extend(mods(tab));
            rows.push(Row::SpeakerTest);
        }
        Tab::Hotkeys => {
            rows.extend((0..hotkeys::HOTKEYS.len()).map(Row::Hotkey));
            rows.push(Row::HotkeysReset);
        }
        Tab::Advanced => {
            rows.extend(switches(tab));
            rows.extend(mods(tab));
            rows.push(Row::SkipLauncher);
            if XDG_OFFERED {
                rows.push(Row::Files);
            }
        }
    }
    rows.extend([Row::Start, Row::Quit]);
    rows
}

/// A switch's label and its tab: a label that starts `advanced:`, `graphics:` or `sound:` in
/// `recompSwitches` sits on that tab.
fn switch_label(game: &Game, index: usize) -> (&'static str, Tab) {
    Tab::split_label(game.switches[index].2)
}

/// A mod's label and its tab: the original's sound options (`SOUND_PAGE`) are on Sound, a
/// `//! launcher-advanced:` mod on Advanced, and a label may start `graphics:` or `sound:` as a
/// switch's does.
fn mod_label(game: &Game, index: usize) -> (&'static str, Tab) {
    let row = &game.mods[index];
    let (label, tab) = Tab::split_label(row.label);
    let tab = match tab {
        Tab::Main if SOUND_PAGE.contains(&row.file) => Tab::Sound,
        Tab::Main if row.advanced => Tab::Advanced,
        other => other,
    };
    (label, tab)
}

/// A row's rectangle. A tab's rows get shorter when there are too many to fit at the usual
/// height, down to a little more than the font; Start and Quit have the footer.
fn row_area(rows: &[Row], index: usize, tab: Tab) -> [f32; 4] {
    match rows[index] {
        Row::Start => return [MARGIN, FOOTER_TOP, START_WIDTH, FOOTER_HEIGHT],
        Row::Quit => {
            let left = MARGIN + START_WIDTH + FOOTER_GAP;
            return [left, FOOTER_TOP, WIDTH - MARGIN - left, FOOTER_HEIGHT];
        }
        _ => {}
    }
    let top = if tab == Tab::Main { MAIN_ROWS_TOP } else { ROWS_TOP };
    let count = rows.len().saturating_sub(FOOTER_ROWS).max(1);
    let pitch = ((ROWS_BOTTOM - top) / count as f32).min(ROW_HEIGHT + ROW_GAP);
    let gap = (pitch * ROW_GAP / (ROW_HEIGHT + ROW_GAP)).max(1.0);
    [MARGIN, top + index as f32 * pitch, WIDTH - 2.0 * MARGIN, pitch - gap]
}

/// A row's label.
fn label_of(game: &Game, row: Row) -> &'static str {
    match row {
        Row::Folder => "Choose folder...",
        Row::File => "Choose a disc image or game file",
        Row::Patch => PATCH_LABEL,
        Row::Scale => "3D resolution",
        Row::Drawing => "3D drawn by",
        Row::Display => "Display",
        Row::Msaa => "Anti-aliasing",
        Row::Renderer => "Renderer",
        Row::Vsync => "VSync",
        Row::Language => "Text language",
        Row::LanguagePack => "Language",
        Row::SpeakerTest => "Speaker test...",
        Row::Switch(switch) => switch_label(game, switch).0,
        Row::Mod(index) => mod_label(game, index).0,
        Row::Files => "Files kept",
        Row::SkipLauncher => "Skip launcher next time",
        Row::Hotkey(index) => hotkeys::HOTKEYS[index].label,
        Row::HotkeysReset => "Reset to defaults",
        Row::Start => "Start game",
        Row::Quit => "Quit",
    }
}

/// The tab bar: the tabs, the open one in the chosen colour, and the marks that say LB and RB
/// change tabs.
fn draw_tab_bar(sdl: &Sdl, tabs: &[Tab], open: Tab) {
    for (area, tab) in tabs::areas(tabs, BAR_TOP).into_iter().zip(tabs) {
        let [x, y, width, _] = area;
        let is_open = *tab == open;
        sdl.panel_with(area, is_open, false);
        let label = tab.label();
        sdl.write_small(x + (width - font::SMALL.text_width(label)) / 2.0, y + 1.0, label, if is_open { theme().value } else { theme().dim });
    }
    for (area, label) in tabs::badges(BAR_TOP).into_iter().zip(["LB", "RB"]) {
        sdl.rect(area, theme().dim, false);
        sdl.write_small(area[0] + (area[2] - font::SMALL.text_width(label)) / 2.0, area[1] + 1.0, label, theme().dim);
    }
}

/// The game's folder and what was found in it, at the top of the main tab: information, not a
/// row.
fn draw_info(sdl: &Sdl, settings: &Settings, status: &(String, bool)) {
    let theme = theme();
    sdl.panel_with([MARGIN, INFO_TOP, WIDTH - 2.0 * MARGIN, INFO_HEIGHT], false, false);
    let left = MARGIN + 4.0;
    sdl.write_small(left, INFO_TOP + 3.0, "Game files", theme.text);
    let [first, second] = path_lines(&absolute(&settings.folder));
    sdl.write_small(left, INFO_TOP + 15.0, &first, theme.value);
    sdl.write_small(left, INFO_TOP + 26.0, &second, theme.value);
    sdl.write_whole(left, INFO_TOP + 38.0, &status.0, if status.1 { theme.good } else { theme.bad });
}

/// The hint under the footer on tabs without a line of their own.
const TAB_HINT: [&str; 2] = ["LB/RB or Q/E: change tab", "Arrows/d-pad, Enter/A, Esc: back"];

fn draw(sdl: &Sdl, game: &Game, settings: &Settings, status: &(String, bool), warning: &Option<[String; 2]>, selected: usize, tab: Tab, tabs: &[Tab], waiting: bool) {
    sdl.background();
    sdl.header(&game.title.to_uppercase(), game.version);
    draw_tab_bar(sdl, tabs, tab);
    let all = rows(game, settings, tab);
    if tab == Tab::Main {
        draw_info(sdl, settings, status);
    }
    let keys = hotkeys::all();
    for (index, row) in all.iter().enumerate() {
        let area = row_area(&all, index, tab);
        let [x, top, width, height] = area;
        sdl.panel(area, index == selected);
        // Start and Quit are the buttons of the footer, in the usual size; the rows' text is
        // smaller.
        let text_font = if matches!(row, Row::Start | Row::Quit) { &font::NORMAL } else { &font::ROW };
        let line = top + (height - text_font.height) / 2.0;
        let left = MARGIN + 4.0;
        let label = label_of(game, *row);
        let centred = x + (width - text_font.text_width(label)) / 2.0;
        match row {
            Row::Folder | Row::File => sdl.write_row(left, line, label, theme().text),
            Row::SkipLauncher if !status.1 => {
                // Offered only once the game folder checks out.
                sdl.write_row(left, line, label, theme().dim);
                sdl.write_right(line, "Off", theme().dim);
            }
            Row::Hotkey(hotkey) => {
                sdl.write_row(left, line, label, theme().text);
                let value = if waiting && index == selected { HOTKEY_WAITING.to_string() } else { hotkeys::display_name(keys[*hotkey]) };
                sdl.write_right(line, &value, theme().value);
            }
            Row::Scale if fixed_resolution(game, settings) => {
                // Greyed out, with no arrows: there's nothing to choose.
                sdl.write_row(left, line, label, theme().dim);
                sdl.write_right(line, "640 x 480", theme().dim);
            }
            Row::Drawing if fixed_resolution(game, settings) => {
                // The game's own software renderer runs on the processor.
                sdl.write_row(left, line, label, theme().dim);
                sdl.write_right(line, "CPU", theme().dim);
            }
            Row::Patch => {
                sdl.write_row(left, line, label, theme().text);
                let picked = std::path::Path::new(&settings.patch).file_name().map(|name| shorten_to(&name.to_string_lossy(), 14));
                sdl.write_right(line, picked.as_deref().unwrap_or(PATCH_ACTION), if picked.is_some() { theme().value } else { theme().dim });
            }
            Row::HotkeysReset | Row::SpeakerTest => sdl.write_row(centred, line, label, theme().text),
            Row::Quit => sdl.write(centred, line, label, theme().text),
            Row::Start => sdl.write(centred, line, label, if status.1 { theme().good } else { theme().dim }),
            _ => {
                sdl.write_row(left, line, label, theme().text);
                sdl.write_right(line, &value_text(game, *row, settings).unwrap_or_default(), theme().value);
            }
        }
    }
    // On the Language row, the disc its choices come from takes the hints' place.
    let disc = (warning.is_none() && all.get(selected) == Some(&Row::LanguagePack) && !settings.language_disc.is_empty()).then(|| disc_lines(&settings.language_disc));
    if let Some(disc) = &disc {
        for (index, line) in disc.iter().enumerate() {
            sdl.write_small((WIDTH - font::SMALL.text_width(line)) / 2.0, HEIGHT - 33.0 + index as f32 * 10.0, line, theme().value);
        }
    }
    // A warning takes the place of the two hint lines, which are the least needed.
    let lines = match warning {
        Some([first, second]) => [(first.as_str(), theme().warning), (second.as_str(), theme().warning)],
        None if tab == Tab::Hotkeys && waiting => [(HOTKEY_WAITING_HINT[0], theme().value), (HOTKEY_WAITING_HINT[1], theme().dim)],
        None if tab == Tab::Hotkeys => [(HOTKEY_HINT[0], theme().dim), (HOTKEY_HINT[1], theme().dim)],
        None if tab == Tab::Main => {
            let keys = if !status.1 { PROBLEM_HINT } else { "Arrows/d-pad, Enter/A, Esc to quit" };
            // The game is found: the CD's other languages come next.
            let hint = if settings.language_disc.is_empty() && status.1 { "More languages: choose the CD above" } else { "Drop a disc image or folder here" };
            [(hint, theme().dim), (keys, theme().dim)]
        }
        None => {
            let hint = if tab == Tab::Graphics && fixed_resolution(game, settings) {
                "Software draws 3D at 640 x 480"
            } else if tab == Tab::Graphics && settings.processor && settings.scale >= 4 {
                "Higher 3D resolutions need a fast CPU"
            } else if tab == Tab::Sound {
                // FAKK 2 saves the settings when the game starts, not when the launcher is left.
                "Kept when you start the game"
            } else {
                TAB_HINT[0]
            };
            [(hint, theme().dim), (TAB_HINT[1], theme().dim)]
        }
    };
    for (index, (text, colour)) in lines.iter().enumerate().filter(|_| disc.is_none()) {
        // Between the last row and the frame's inner edge, clear of the gold (user, 2026-11-30).
        sdl.write_small((WIDTH - font::SMALL.text_width(text)) / 2.0, HEIGHT - 33.0 + index as f32 * 10.0, text, *colour);
    }
    if !TAKING_PICTURE.load(std::sync::atomic::Ordering::Relaxed) {
        unsafe { (sdl.present)(sdl.renderer) };
    }
}

/// Set while `snapshot` draws, so the drawing stays in the renderer to be read.
static TAKING_PICTURE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The `launcher:NAME` script step, for the README's picture of the launcher
/// (`release/launcher.png`): with a display (`./port recomp NAME "display
/// launcher:launcher"`), the launcher is drawn once and saved as NAME.png
/// beside the run's other pictures, and the scripted run goes on without it.
pub fn snapshot(game: &Game, settings: &Settings) {
    let Ok(script) = std::env::var("RECOMP_SCRIPT") else { return };
    // `speakers:NAME` is the speaker test's page, saved the same way.
    if let Some(name) = script.split_whitespace().find_map(|step| step.strip_prefix("speakers:")) {
        speakers::picture(game, name);
    }
    let Some(name) = script.split_whitespace().find_map(|step| step.strip_prefix("launcher:")) else { return };
    // Printed first, so that a run without a window can test the checks.
    let status = folder_status(game, &settings.folder, &settings.patch);
    let warning = cd_warning(&status).or_else(|| loader::check_choices(game, settings)).or_else(|| folder_warning(&settings.folder));
    println!("launcher status: {}", status.0);
    if let Some([first, second]) = &warning {
        println!("launcher warning: {first} / {second}");
    }
    let _ = THEME.set(Theme::parse(game.theme));
    let Some(sdl) = Sdl::open(game) else {
        println!("no window for the launcher's picture");
        return;
    };
    let tab_list = tabs(game, settings);
    // `waiting` draws the Hotkeys tab as it is while a key is awaited, which has the longest texts.
    // `chosen` is the row the picture has chosen: Start unless it names another.
    let picture_of = |name: &str, tab: Tab, waiting: bool, chosen: Option<Row>| {
        let all = rows(game, settings, tab);
        let start = chosen.and_then(|row| all.iter().position(|other| *other == row)).or_else(|| all.iter().position(|row| *row == Row::Start)).unwrap_or(0);
        TAKING_PICTURE.store(true, std::sync::atomic::Ordering::Relaxed);
        draw(&sdl, game, settings, &status, &warning, start, tab, &tab_list, waiting);
        TAKING_PICTURE.store(false, std::sync::atomic::Ordering::Relaxed);
        save_picture(&sdl, name);
    };
    picture_of(name, Tab::Main, false, None);
    // With a language disc chosen, the Language row shows the disc in the hints' place.
    if !settings.language_disc.is_empty() {
        picture_of(&format!("{name}-language"), Tab::Main, false, Some(Row::LanguagePack));
    }
    // Each other tab too, as NAME-graphics.png and so on.
    for tab in tab_list.iter().skip(1) {
        picture_of(&format!("{name}-{}", tab.label().to_lowercase()), *tab, *tab == Tab::Hotkeys, None);
    }
    if let Some(message) = problem_text(game, &settings.folder, &settings.patch) {
        println!("launcher message: {message}");
        draw_message(&sdl, game, "Game files", &message_lines(&message), 0, BACK, None);
        save_picture(&sdl, &format!("{name}-message"));
    }
    sdl.close();
}

/// Saves what's drawn as NAME.png beside the run's other pictures.
fn save_picture(sdl: &Sdl, name: &str) {
    const PIXELFORMAT_RGB24: u32 = 0x1710_1803;
    unsafe {
        let read = (sdl.read_pixels)(sdl.renderer, std::ptr::null());
        let rgb = if read.is_null() { read } else { (sdl.convert_surface)(read, PIXELFORMAT_RGB24) };
        if !rgb.is_null() {
            let base = rgb as *const u8;
            let (width, height, pitch) = (*(base.add(8) as *const i32), *(base.add(12) as *const i32), *(base.add(16) as *const i32));
            let pixels = *(base.add(24) as *const *const u8);
            let mut rows = Vec::with_capacity((width * height * 3) as usize);
            for y in 0..height {
                rows.extend_from_slice(std::slice::from_raw_parts(pixels.add((y * pitch) as usize), (width * 3) as usize));
            }
            let out = std::env::var("RECOMP_OUT").unwrap_or_else(|_| ".".to_string());
            crate::host::script::write_png(&format!("{out}/{name}.png"), width as u32, height as u32, &rows);
            println!("launcher saved as {name}.png");
            (sdl.destroy_surface)(rgb);
        }
        if !read.is_null() {
            (sdl.destroy_surface)(read);
        }
    }
}

/// Whether the chosen renderer draws 3D at 640x480 whatever the resolution row says. Only Glide
/// is drawn by the runtime, at any size. The chosen resolution is kept for when Glide is chosen
/// again.
fn fixed_resolution(game: &Game, settings: &Settings) -> bool {
    game.renderers.get(settings.renderer).is_some_and(|(_, label)| label.eq_ignore_ascii_case("Software"))
}

/// The value a setting row shows on its right, between its arrows.
fn value_text(game: &Game, row: Row, settings: &Settings) -> Option<String> {
    let value = match row {
        Row::Scale if fixed_resolution(game, settings) => return None,
        Row::Scale => format!("{} x {}", 640 * settings.scale, 480 * settings.scale),
        Row::Drawing if fixed_resolution(game, settings) => return None,
        // "Graphics card (OpenGL)" doesn't fit beside the label.
        Row::Drawing => (if settings.processor { "CPU" } else { "GPU (OpenGL)" }).to_string(),
        Row::Display => (if settings.fullscreen { "Fullscreen" } else { "Window" }).to_string(),
        Row::Vsync => (if settings.vsync { "On" } else { "Off" }).to_string(),
        Row::Msaa => recomp_msaa::LABELS[recomp_msaa::choice_of(settings.msaa)].to_string(),
        Row::Renderer => game.renderers.get(settings.renderer)?.1.to_string(),
        Row::Language => game.languages.get(settings.language)?.1.to_string(),
        Row::LanguagePack if settings.language_pack.is_empty() => "As installed".to_string(),
        // The disc it comes from is named under the rows (`disc_lines`).
        Row::LanguagePack => super::language_pack::label(&settings.language_pack).to_string(),
        Row::Switch(switch) => (if settings.switches[switch] { "On" } else { "Off" }).to_string(),
        Row::Mod(index) => game.mods[index].values.get(settings.mods[index])?.to_string(),
        Row::Files => (if settings.xdg { "Home (XDG)" } else { "Beside program" }).to_string(),
        Row::SkipLauncher => (if settings.skip_launcher { "On" } else { "Off" }).to_string(),
        _ => return None,
    };
    Some(format!("< {value} >"))
}

/// The step a click at `x` on a row means: down on its `<`, up on its `>`, and
/// otherwise what Enter does.
fn click_step(game: &Game, row: Row, settings: &Settings, x: f32) -> i32 {
    let Some(text) = value_text(game, row, settings) else { return 0 };
    let right = WIDTH - MARGIN - 4.0;
    let character = font::ROW.width;
    let left = right - font::ROW.text_width(&text);
    // A little wider than the arrow itself, which is one character.
    if (left - character..left + 1.5 * character).contains(&x) {
        -1
    } else if (right - 1.5 * character..right + character).contains(&x) {
        1
    } else {
        0
    }
}

/// Changes a setting by one step, or does what a button row does. Returns the
/// outcome when the launcher is done.
fn change(sdl: &Sdl, game: &Game, row: Row, step: i32, settings: &mut Settings, ready: bool) -> Option<bool> {
    note(&format!("pressed {row:?}, step {step}"));
    match row {
        Row::Folder => {
            let start = dialog_start(&settings.folder);
            unsafe { (sdl.pick_folder)(folder_picked, std::ptr::null_mut(), sdl.window, start.as_ptr(), false) };
        }
        Row::File => {
            let start = dialog_start(&settings.folder);
            unsafe { (sdl.pick_file)(folder_picked, std::ptr::null_mut(), sdl.window, std::ptr::null(), 0, start.as_ptr(), false) };
        }
        Row::Patch => {
            let start = dialog_start(if settings.patch.is_empty() { &settings.folder } else { &settings.patch });
            unsafe { (sdl.pick_file)(patch_picked, std::ptr::null_mut(), sdl.window, std::ptr::null(), 0, start.as_ptr(), false) };
        }
        Row::Scale if fixed_resolution(game, settings) => {}
        Row::Scale => {
            let next = settings.scale as i32 + if step == 0 { 1 } else { step };
            settings.scale = if next > LAST_SCALE as i32 { FIRST_SCALE } else if next < FIRST_SCALE as i32 { LAST_SCALE } else { next as u32 };
        }
        Row::Drawing if fixed_resolution(game, settings) => {}
        Row::Drawing => settings.processor = !settings.processor,
        Row::Display => settings.fullscreen = !settings.fullscreen,
        Row::Vsync => settings.vsync = !settings.vsync,
        Row::Msaa => settings.msaa = recomp_msaa::after(settings.msaa, step),
        Row::Renderer => {
            let count = game.renderers.len() as i32;
            settings.renderer = (settings.renderer as i32 + if step == 0 { 1 } else { step }).rem_euclid(count) as usize;
        }
        Row::Language => {
            let count = game.languages.len() as i32;
            settings.language = (settings.language as i32 + if step == 0 { 1 } else { step }).rem_euclid(count) as usize;
        }
        Row::LanguagePack => {
            let choices = pack_choices(&settings.language_disc);
            let at = choices.iter().position(|code| code.eq_ignore_ascii_case(&settings.language_pack)).unwrap_or(0) as i32;
            let next = (at + if step == 0 { 1 } else { step }).rem_euclid(choices.len() as i32) as usize;
            settings.language_pack = choices[next].to_string();
        }
        Row::Switch(index) => settings.switches[index] = !settings.switches[index],
        Row::Mod(index) => {
            let count = game.mods[index].values.len() as i32;
            settings.mods[index] = (settings.mods[index] as i32 + if step == 0 { 1 } else { step }).rem_euclid(count) as usize;
        }
        Row::Files => settings.xdg = !settings.xdg,
        Row::SkipLauncher if ready => settings.skip_launcher = !settings.skip_launcher,
        Row::HotkeysReset if step == 0 => hotkeys::reset(),
        Row::SpeakerTest if step == 0 => speakers::play(sdl, game, "back"),
        Row::Start if step == 0 && ready => return Some(true),
        Row::Quit if step == 0 => return Some(false),
        _ => {}
    }
    None
}

/// The Hotkeys tab's texts, each short enough for its line in the small font
/// (`hotkey_texts_fit_the_screen`).
const HOTKEY_WAITING: &str = "Press a key or button";
const HOTKEY_WAITING_HINT: [&str; 2] = ["Press a key or button", "Esc/B: cancel"];
const HOTKEY_HINT: [&str; 2] = ["Enter/A: change   Del/X: none", "LB/RB or Q/E: tab, Esc/B: back"];

/// What a key or button does on the Hotkeys tab while a hotkey waits for its new key: the
/// next key or button becomes the hotkey's, and Escape or B cancels. Returns the new key, if one
/// was set.
fn hotkey_answer(index: usize, kind: u32, key: u32, button: u8) -> Option<u32> {
    match kind {
        EVENT_KEY_DOWN if key != KEY_ESCAPE => {
            hotkeys::set(index, key);
            Some(key)
        }
        EVENT_GAMEPAD_BUTTON_DOWN if button != BUTTON_EAST => {
            hotkeys::set(index, hotkeys::pad(button));
            Some(hotkeys::pad(button))
        }
        _ => None,
    }
}

pub fn show(game: &Game, mut settings: Settings) -> Outcome {
    let gave_folder = std::env::args().skip(1).any(|argument| !argument.starts_with("--"));
    load(game, &mut settings, gave_folder);
    let _ = THEME.set(Theme::parse(game.theme));
    note_settings(game, &settings);
    note("opening the window");
    let Some(sdl) = Sdl::open(game) else {
        note(&format!("no window: {}", sdl_error()));
        return Outcome::Unavailable(settings);
    };
    note("window open, checking the game");
    let mut tab = Tab::Main;
    // The patch row is on the main tab only, so the other tabs are the same for every choice.
    let tabs = tabs(game, &settings);
    let mut all = rows(game, &settings, tab);
    // The rows change with the patch row, so Start's place is looked up each time.
    let start_of = |all: &[Row]| all.iter().position(|row| *row == Row::Start).unwrap_or(0);
    let mut status = folder_status(game, &settings.folder, &settings.patch);
    note(&status.0);
    // Whether the chosen hotkey waits for its key.
    let mut waiting = false;
    // Files there twice, which walks the folder, and the mods' checks of the
    // choices, which are quick and follow every change.
    let mut warning = folder_warning(&settings.folder);
    let mut checked = loader::check_choices(game, &settings);
    // Why a disc picked as the game was taken as the language disc. It goes before
    // the other warnings, until the next game files are picked.
    let mut disc_warning: Option<[String; 2]> = None;
    // Why starting failed, with the row's line for it, until other files are picked.
    let mut failure: Option<(&str, String)> = None;
    // Start is ready to press, unless the folder needs choosing first.
    let mut selected = if status.1 { start_of(&all) } else { 0 };
    let mut event = Event([0; 128]);
    let finished = loop {
        let mut result = None;
        let mut show_problem = false;
        while unsafe { (sdl.poll)(&mut event) } {
            unsafe { (sdl.convert)(sdl.renderer, &mut event) };
            let kind = event.u32_at(0);
            // A hotkey waits for its key: every key and button is the answer, the ones that
            // change tabs and rows too, and only Escape and B cancel.
            if waiting {
                if kind == EVENT_QUIT {
                    result = Some(false);
                    break;
                }
                if let Row::Hotkey(hotkey) = all[selected] {
                    let answer = hotkey_answer(hotkey, kind, event.u32_at(28), event.0[20]);
                    if let Some(key) = answer {
                        note(&format!("hotkey {} set to {}", hotkeys::HOTKEYS[hotkey].name, hotkeys::display_name(key)));
                    }
                    if answer.is_some() || matches!(kind, EVENT_KEY_DOWN | EVENT_GAMEPAD_BUTTON_DOWN) {
                        waiting = false;
                    }
                }
                continue;
            }
            // Delete, Backspace or X turns the chosen hotkey off: no key triggers it.
            let clear = match kind {
                EVENT_KEY_DOWN => matches!(event.u32_at(28), KEY_DELETE | KEY_BACKSPACE),
                EVENT_GAMEPAD_BUTTON_DOWN => event.0[20] == BUTTON_WEST,
                _ => false,
            };
            if clear {
                if let Row::Hotkey(hotkey) = all[selected] {
                    hotkeys::set(hotkey, hotkeys::NONE);
                    note(&format!("hotkey {} turned off", hotkeys::HOTKEYS[hotkey].name));
                }
                continue;
            }
            // LB and RB, Q and E, Page Up and Page Down, Ctrl+Tab, or a click on a tab.
            let tab_step = match kind {
                EVENT_KEY_DOWN => tabs::key_step(event.u32_at(28), event.0[32]),
                EVENT_GAMEPAD_BUTTON_DOWN => tabs::button_step(event.0[20]),
                _ => None,
            };
            let clicked = if kind == EVENT_MOUSE_BUTTON_DOWN { tabs::at(&tabs, BAR_TOP, event.f32_at(28), event.f32_at(32)).map(|index| tabs[index]) } else { None };
            if let Some(next) = clicked.or_else(|| tab_step.map(|step| tabs::stepped(&tabs, tab, step))) {
                if next != tab {
                    tab = next;
                    all = rows(game, &settings, tab);
                    selected = 0;
                    note(&format!("tab {}", tab.label()));
                }
                continue;
            }
            let action = match kind {
                EVENT_QUIT => Some((None, 0, true)),
                EVENT_KEY_DOWN => match event.u32_at(28) {
                    KEY_UP => Some((Some(-1), 0, false)),
                    KEY_DOWN => Some((Some(1), 0, false)),
                    KEY_LEFT => Some((None, -1, false)),
                    KEY_RIGHT => Some((None, 1, false)),
                    KEY_RETURN | KEY_SPACE => Some((None, 0, false)),
                    KEY_ESCAPE => Some((None, 0, true)),
                    _ => None,
                },
                EVENT_GAMEPAD_ADDED => {
                    unsafe { (sdl.open_gamepad)(event.u32_at(16)) };
                    None
                }
                EVENT_GAMEPAD_BUTTON_DOWN => match event.0[20] {
                    BUTTON_UP => Some((Some(-1), 0, false)),
                    BUTTON_DOWN => Some((Some(1), 0, false)),
                    BUTTON_LEFT => Some((None, -1, false)),
                    BUTTON_RIGHT => Some((None, 1, false)),
                    BUTTON_SOUTH => Some((None, 0, false)),
                    BUTTON_START => {
                        // Start game, from any tab.
                        selected = all.iter().position(|row| *row == Row::Start).unwrap_or(0);
                        Some((None, 0, false))
                    }
                    BUTTON_EAST => Some((None, 0, true)),
                    _ => None,
                },
                kind @ (EVENT_MOUSE_MOTION | EVENT_MOUSE_BUTTON_DOWN) => {
                    let (x, y) = (event.f32_at(28), event.f32_at(32));
                    let hit = (0..all.len()).find(|index| {
                        let [left, top, width, height] = row_area(&all, *index, tab);
                        (left..left + width).contains(&x) && (top..top + height).contains(&y)
                    });
                    match hit {
                        Some(index) => {
                            selected = index;
                            (kind == EVENT_MOUSE_BUTTON_DOWN).then(|| (None, click_step(game, all[index], &settings, x), false))
                        }
                        None => None,
                    }
                }
                EVENT_DROP_FILE => {
                    take_drop(&event);
                    None
                }
                _ => None,
            };
            let Some((movement, step, quit)) = action else { continue };
            // Escape and B go back to the main tab before they leave the launcher, and
            // closing the window always quits.
            if quit && kind != EVENT_QUIT && tab != Tab::Main {
                tab = Tab::Main;
                all = rows(game, &settings, tab);
                selected = 0;
                continue;
            }
            if quit {
                result = Some(false);
                break;
            }
            if let Some(movement) = movement {
                selected = (selected as i32 + movement).rem_euclid(all.len() as i32) as usize;
                continue;
            }
            let row = all[selected];
            // Left and right move between the two buttons of the footer.
            if step != 0 && matches!(row, Row::Start | Row::Quit) {
                if (row == Row::Start) == (step > 0) {
                    selected = all.iter().position(|other| *other != row && matches!(other, Row::Start | Row::Quit)).unwrap_or(selected);
                }
                continue;
            }
            // A hotkey's row waits for its new key.
            if step == 0 && matches!(row, Row::Hotkey(_)) {
                waiting = true;
                continue;
            }
            // Start with files that can't be used says why.
            if all[selected] == Row::Start && step == 0 && !status.1 {
                show_problem = true;
                break;
            }
            let row = all[selected];
            let done = change(&sdl, game, row, step, &mut settings, status.1);
            // Where files are kept holds from the moment it's picked, not only from the
            // start: installing, unpacking and copying write there, and an install is
            // looked for there. Saving takes it up.
            if row == Row::Files {
                save(game, &settings);
                // The folders couldn't be made: the row says what's so.
                settings.xdg = xdg_on();
                status = folder_status(game, &settings.folder, &settings.patch);
                note(&status.0);
                failure = None;
                all = rows(game, &settings, tab);
                selected = all.iter().position(|row| *row == Row::Files).unwrap_or(0);
            }
            checked = loader::check_choices(game, &settings);
            if let Some(done) = done {
                result = Some(done);
                break;
            }
        }
        // The CD holds only the game's first version, packed in its installer, but all its
        // languages: picked as the game, it's taken as the language disc instead, and the
        // game folder stays.
        let mut picked_game = PICKED.lock().unwrap().take();
        if let Some(picked) = picked_game.as_deref() {
            let place = disc_place(picked);
            let as_game = game_place(game, picked);
            // The game's CD is installed from; only another disc with the packs (such as a
            // copy of their folders) is taken as the language disc.
            let is_cd = loader::from_cd(game, &as_game, "").is_some();
            if !is_cd && !folder_status(game, &as_game, "").1 && !super::language_pack::available(&place).is_empty() {
                note(&format!("{picked:?} isn't the game but has its languages: taken as the language disc"));
                *PICKED_DISC.lock().unwrap() = Some(place);
                disc_warning = Some(OLD_DISC_WARNING.map(str::to_string));
                picked_game = None;
            }
        }
        if let Some(picked) = PICKED_DISC.lock().unwrap().take() {
            note(&format!("language disc {picked:?}"));
            settings.language_disc = disc_place(&picked);
            // A language that disc doesn't have goes back to the installed one.
            if !pack_choices(&settings.language_disc).iter().any(|code| code.eq_ignore_ascii_case(&settings.language_pack)) {
                settings.language_pack = String::new();
            }
        }
        if let Some(picked) = picked_game {
            note(&format!("picked {picked:?}"));
            disc_warning = None;
            settings.folder = game_place(game, &picked);
            // The game's CD is also where its other languages are.
            if loader::check_files(game, &settings.folder).is_err() && loader::from_cd(game, &settings.folder, &settings.patch).is_some() {
                settings.language_disc = settings.folder.clone();
            }
            status = folder_status(game, &settings.folder, &settings.patch);
            note(&status.0);
            failure = None;
            show_problem = !status.1 && status.0 != CD_NEEDS_PATCH;
            warning = folder_warning(&settings.folder);
            checked = loader::check_choices(game, &settings);
            // The folder's rows are on the main tab.
            tab = Tab::Main;
            waiting = false;
            all = rows(game, &settings, tab);
            selected = if status.1 { start_of(&all) } else if all.contains(&Row::Patch) { all.iter().position(|row| *row == Row::Patch).unwrap_or(0) } else { 0 };
        }
        if let Some(picked) = PICKED_PATCH.lock().unwrap().take() {
            note(&format!("patch {picked:?}"));
            settings.patch = picked;
            status = folder_status(game, &settings.folder, &settings.patch);
            note(&status.0);
            failure = None;
            show_problem = !status.1 && status.0 != CD_NEEDS_PATCH;
            all = rows(game, &settings, tab);
            selected = if status.1 { start_of(&all) } else { selected.min(all.len() - 1) };
        }
        // The game's CD is installed from before the game starts (with the patch, if its
        // programs aren't 1.02), and the folder it went to is what's remembered.
        if result == Some(true) && loader::check_files(game, &settings.folder).is_err() && loader::from_cd(game, &settings.folder, &settings.patch).is_some() {
            note("installing from the CD");
            let mut shown = progress_screen(&sdl, game, "Installing from the CD");
            match loader::install_from_cd(game, &settings.folder, &settings.patch, &settings.language_pack, &mut |written, total| {
                shown(written, total);
                true
            }) {
                Ok(folder) => {
                    settings.folder = folder;
                    settings.patch = String::new();
                }
                Err(problem) => {
                    note(&problem);
                    status = (INSTALL_FAILED.to_string(), false);
                    failure = Some((INSTALL_FAILED, problem));
                    show_problem = true;
                    tab = Tab::Main;
                    all = rows(game, &settings, tab);
                    selected = 0;
                    result = None;
                }
            }
        }
        // A disc image is unpacked before the game starts, and the folder it went to is what's
        // remembered. If that fails the launcher stays, with the reason where the folder's
        // state is shown.
        if result == Some(true) && disc::is_image(std::path::Path::new(&settings.folder)) {
            note("unpacking the disc image");
            match unpack_image(&sdl, game, &settings.folder) {
                Ok(folder) => settings.folder = folder,
                Err(problem) => {
                    note(&problem);
                    status = (UNPACK_FAILED.to_string(), false);
                    failure = Some((UNPACK_FAILED, problem));
                    show_problem = true;
                    tab = Tab::Main;
                    all = rows(game, &settings, tab);
                    selected = 0;
                    result = None;
                }
            }
        }
        // A game folder that can't be written to, such as a mounted disc, is copied first,
        // since the game saves beside its files.
        if result == Some(true) && !disc::is_writable(std::path::Path::new(&settings.folder)) {
            note("copying the read-only game folder");
            match copy_read_only(&sdl, game, &settings.folder) {
                Ok(folder) => settings.folder = folder,
                Err(problem) => {
                    note(&problem);
                    status = (COPY_FAILED.to_string(), false);
                    failure = Some((COPY_FAILED, problem));
                    show_problem = true;
                    tab = Tab::Main;
                    all = rows(game, &settings, tab);
                    selected = 0;
                    result = None;
                }
            }
        }
        if show_problem && result.is_none() {
            let message = match &failure {
                Some((title, problem)) => Some((*title, problem.clone())),
                None => problem_text(game, &settings.folder, &settings.patch).map(|problem| ("Game files", problem)),
            };
            if let Some((title, message)) = message {
                if message_page(&sdl, game, title, &message) {
                    result = Some(false);
                }
            }
        }
        if let Some(done) = result {
            break done;
        }
        // A mod's check knows the game, so it says more than files there twice.
        draw(&sdl, game, &settings, &status, &disc_warning.clone().or_else(|| cd_warning(&status)).or_else(|| checked.clone()).or_else(|| warning.clone()), selected, tab, &tabs, waiting);
        unsafe { (sdl.delay)(FRAME_MILLISECONDS) };
    };
    note(if finished { "closing to start the game" } else { "closing, the player quit" });
    note_settings(game, &settings);
    sdl.close();
    close(game, settings, finished)
}

/// What the launcher hands on when it closes, to start the game (`finished`)
/// or not. The settings are kept either way: a row changed and then left with
/// Quit (or Escape) stays changed at the next start (user, 2026-12-12: "clicking
/// quit should save the settings", as Drakan's, Extreme Assault's and the shared
/// launcher do).
fn close(game: &Game, settings: Settings, finished: bool) -> Outcome {
    save(game, &settings);
    if finished {
        Outcome::Start(settings)
    } else {
        Outcome::Quit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkey_texts_fit_the_screen() {
        // A line centred stays inside the frame.
        for line in HOTKEY_WAITING_HINT.into_iter().chain(HOTKEY_HINT).chain(TAB_HINT) {
            assert!(font::SMALL.text_width(line) <= WIDTH - 2.0 * MARGIN, "{line:?}");
        }
        // A hotkey's name shares its row with the wait for its key.
        for hotkey in hotkeys::HOTKEYS.iter() {
            assert!(font::ROW.text_width(hotkey.label) + font::ROW.width + font::ROW.text_width(HOTKEY_WAITING) <= WIDTH - 2.0 * MARGIN - 8.0, "{}", hotkey.label);
        }
    }

    #[test]
    fn window_fits_the_screen() {
        // 1024x768 with a taskbar: 640x480.
        assert_eq!(window_scale(Some((1024, 728))), 2);
        // With no taskbar, 960x720 and its title bar just fit.
        assert_eq!(window_scale(Some((1024, 768))), 3);
        assert_eq!(window_scale(Some((1920, 1040))), 4);
        assert_eq!(window_scale(Some((3840, 2100))), 4);
        assert_eq!(window_scale(Some((800, 560))), 2);
        assert_eq!(window_scale(Some((640, 400))), 1);
        assert_eq!(window_scale(None), FALLBACK_WINDOW_SCALE);
        assert_eq!(window_scale(Some((0, 0))), FALLBACK_WINDOW_SCALE);
    }

    #[test]
    fn disc_and_patch_texts_fit_inside_the_box() {
        // They're drawn in the small font, on a line of the information panel or under the rows.
        let fits = |line: &str| font::SMALL.text_width(line) <= WIDTH - 2.0 * MARGIN - 8.0;
        let rows = [CD_READY, CD_READY_PATCHED, CD_NEEDS_PATCH, CD_PROBLEM, CD_BAD_PATCH, IMAGE_PROBLEM, INSTALL_FAILED, UNPACK_FAILED, COPY_FAILED, PROBLEM_HINT];
        for line in OLD_DISC_WARNING.iter().chain(&PATCH_WARNING).chain(&rows) {
            assert!(fits(line), "{line:?}");
        }
        // The patch row's label and its action share one line, with a gap.
        assert!(fits(&format!("{PATCH_LABEL}  {PATCH_ACTION}")));
    }

    #[test]
    fn a_disc_is_named_whole_when_it_fits_two_lines() {
        let lines = disc_lines("/home/someone/Heavy Metal - F.A.K.K. 2 (Italy) (Covermount).iso");
        assert_eq!(lines.join(" "), "Languages from Heavy Metal - F.A.K.K. 2 (Italy) (Covermount).iso");
        assert!(lines.iter().all(|line| line.len() <= SMALL_LONGEST), "{lines:?}");
        // A longer name keeps its end, and nothing is lost off the second line.
        for name in ["x".repeat(200), "disc ".repeat(40) + "end.iso"] {
            let lines = disc_lines(&name);
            assert!(lines[1].ends_with(&name[name.len() - 7..]), "{lines:?}");
            assert!(lines.iter().all(|line| line.len() <= SMALL_LONGEST), "{lines:?}");
        }
    }

    #[test]
    fn messages_wrap_without_losing_text() {
        let message = "The CD can't be used:\nno file /home/someone/games/heavy metal/INSTALL/DATA1.HDR\n\nTry another.";
        let lines = wrap(message, 20);
        assert!(lines.iter().all(|line| line.chars().count() <= 20), "{lines:?}");
        let without_space = |text: &str| text.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        assert_eq!(without_space(&lines.concat()), without_space(message));
        // A long path breaks after a separator, and the empty line stays.
        assert!(lines.contains(&"/home/someone/games/".to_string()), "{lines:?}");
        assert!(lines.contains(&String::new()));
        assert_eq!(wrap(&"x".repeat(45), 20).len(), 3);
        // The message page's text stays inside its panel, and the buttons under it
        // hold their labels and don't overlap.
        assert!(MESSAGE_TOP + MESSAGE_LINES as f32 * MESSAGE_PITCH <= MESSAGE_PANEL[1] + MESSAGE_PANEL[3]);
        for (button, labels) in [(COPY, [COPY_LABEL, COPIED_LABEL, COPY_FAILED_LABEL]), (BACK, ["Back"; 3])] {
            let [x, y, width, height] = MESSAGE_BUTTONS[button];
            assert!(y >= MESSAGE_PANEL[1] + MESSAGE_PANEL[3] && y + height <= HEIGHT - 14.0);
            assert!(labels.iter().all(|label| font::ROW.text_width(label) <= width));
            assert_eq!(button_at(x + width / 2.0, y + height / 2.0), Some(button));
        }
        assert_eq!(button_at(WIDTH / 2.0, MESSAGE_TOP), None);
    }

    const FRAME_RATE: loader::ModRow = loader::ModRow { file: "frame_limiter", label: "Frame rate", values: &["Original", "30", "60"], default: 1, advanced: false, hidden: false };
    const ON_OFF: loader::ModRow = loader::ModRow { file: "give_up", label: "Ask", values: &["Off", "On"], default: 1, advanced: false, hidden: false };

    #[test]
    fn mod_values_by_name_or_number() {
        assert_eq!(FRAME_RATE.find("60"), Some(2));
        assert_eq!(FRAME_RATE.find("original"), Some(0));
        // A settings.ini from before choice rows: 1 was "on".
        assert_eq!(FRAME_RATE.find("1"), Some(1));
        assert_eq!(FRAME_RATE.find("3"), None);
        assert_eq!(ON_OFF.find("0"), Some(0));
        assert_eq!(ON_OFF.find("on"), Some(1));
    }

    #[test]
    fn mod_values_from_the_command_line() {
        let arguments = |list: &[&str]| list.iter().map(|argument| argument.to_string()).collect::<Vec<_>>();
        assert_eq!(loader::mod_from_arguments(&FRAME_RATE, &arguments(&["--mod=frame_limiter:60"])), Some(2));
        assert_eq!(loader::mod_from_arguments(&FRAME_RATE, &arguments(&["--mod-off=frame_limiter"])), Some(0));
        assert_eq!(loader::mod_from_arguments(&FRAME_RATE, &arguments(&["--mod=give_up:off"])), None);
        assert_eq!(loader::mod_from_arguments(&ON_OFF, &arguments(&["--mod=give_up:off"])), Some(0));
        assert_eq!(loader::mod_from_arguments(&ON_OFF, &arguments(&["--play"])), None);
    }

    #[test]
    fn header_is_never_cut_off() {
        assert_eq!(header_font("INCUBATION", "0.6-beta").width, font::NORMAL.width);
        // 45 characters: too many for the usual font, so the small one.
        assert_eq!(header_font("DRAKAN: ORDER OF THE FLAME", "0.1-alpha").width, font::SMALL.width);
        // The longest line the recompiler lets through still fits in the small font.
        let longest = "X".repeat(52 - " - RUST - ".len());
        let font = header_font(&longest, "");
        assert!(font.text_width(&longest) + font.text_width(" - RUST - ") <= HEADER_ROOM);
    }

    /// A game with the rows the tabs sort: a renderer choice, a switch on each tab, a mod on
    /// each tab and the sound options.
    fn game_with(switches: &'static [(&'static str, u32, &'static str)], mods: &'static [loader::ModRow]) -> Game {
        Game {
            title: "Test",
            version: "0",
            needs: "",
            command: "",
            switches,
            renderers: &[("glide", "Glide"), ("software", "Software")],
            languages: &[],
            mods,
            checks: &[],
            // The settings read the first program's name to look for the game.
            modules: &[loader::Module { file: "Game.exe", base: 0, sha256: "", name: "" }],
            table: &[],
            icon: &[],
            music: &[],
            registry: &[],
            cd: "",
            theme: "",
        }
    }

    /// A row changed and then left with Quit stays changed next time (user, 2026-12-12).
    #[test]
    fn quitting_the_launcher_keeps_the_settings() {
        let folder = std::env::temp_dir().join(format!("fakk2-launcher-quit-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        recomp_host::settings::set_program_folder_for_tests(Some(folder.clone()));
        let game = game_with(&[], &[THREE_D, SPEAKERS]);
        let next_launch = || {
            let mut settings = loader::settings_from_arguments(&game, &[]);
            load(&game, &mut settings, false);
            settings
        };
        let mut settings = next_launch();
        let (scale, fullscreen, speakers) = (settings.scale, settings.fullscreen, settings.mods[1]);
        settings.scale = if scale == LAST_SCALE { FIRST_SCALE } else { scale + 1 };
        settings.fullscreen = !fullscreen;
        settings.mods[1] = 1 - speakers;
        assert!(matches!(close(&game, settings, false), Outcome::Quit));
        let again = next_launch();
        assert_ne!(again.scale, scale);
        assert_eq!((again.fullscreen, again.mods[1]), (!fullscreen, 1 - speakers));
        // Start keeps them as before.
        let mut settings = again;
        settings.fullscreen = fullscreen;
        assert!(matches!(close(&game, settings, true), Outcome::Start(_)));
        assert_eq!(next_launch().fullscreen, fullscreen);
        recomp_host::settings::set_program_folder_for_tests(None);
        let _ = std::fs::remove_dir_all(&folder);
    }

    const THREE_D: loader::ModRow =loader::ModRow { file: "sound", label: "3D sound", values: &["Off", "On"], default: 1, advanced: false, hidden: false };
    const SPEAKERS: loader::ModRow = loader::ModRow { file: "speakers", label: "Speakers", values: &["Stereo", "Headphones"], default: 0, advanced: false, hidden: false };
    const VIOLENCE: loader::ModRow = loader::ModRow { file: "violence", label: "Violence", values: &["No blood", "Blood"], default: 1, advanced: false, hidden: false };
    const WIDE_VIEW: loader::ModRow = loader::ModRow { file: "wide_view", label: "Wide view", values: &["Off", "On"], default: 1, advanced: true, hidden: false };
    const SHARPER: loader::ModRow = loader::ModRow { file: "sharper", label: "graphics: Sharper edges", values: &["Off", "On"], default: 1, advanced: false, hidden: false };

    #[test]
    fn a_mod_is_on_the_tab_its_row_names() {
        let game = game_with(&[], &[THREE_D, SPEAKERS, VIOLENCE, WIDE_VIEW, SHARPER]);
        let tab_of = |index: usize| mod_label(&game, index).1;
        // The sound options are on Sound whatever their other marks, `launcher-advanced` on
        // Advanced, a `graphics:` label on Graphics, and the rest on Main.
        assert_eq!([tab_of(0), tab_of(1), tab_of(2), tab_of(3), tab_of(4)], [Tab::Sound, Tab::Sound, Tab::Main, Tab::Advanced, Tab::Graphics]);
        assert_eq!(mod_label(&game, 4).0, "Sharper edges");
    }

    #[test]
    fn every_tab_ends_with_start_and_quit_in_the_footer() {
        let game = game_with(&[], &[THREE_D, SPEAKERS, VIOLENCE, WIDE_VIEW, SHARPER]);
        let settings = loader::settings_from_arguments(&game, &[]);
        let shown = tabs(&game, &settings);
        assert_eq!(shown, [Tab::Main, Tab::Graphics, Tab::Sound, Tab::Hotkeys, Tab::Advanced]);
        for tab in shown {
            let all = rows(&game, &settings, tab);
            assert!(all.len() > FOOTER_ROWS, "{tab:?} has rows");
            assert_eq!(all[all.len() - FOOTER_ROWS..], [Row::Start, Row::Quit], "{tab:?}");
            // Every row fits above the footer, and is tall enough for the small font.
            let mut bottom = if tab == Tab::Main { INFO_TOP + INFO_HEIGHT } else { BAR_TOP + tabs::BAR_HEIGHT };
            for index in 0..all.len() - FOOTER_ROWS {
                let [_, top, _, height] = row_area(&all, index, tab);
                assert!(top >= bottom && height >= font::ROW.height, "{tab:?} row {index}");
                bottom = top + height;
            }
            assert!(bottom <= FOOTER_TOP, "{tab:?}");
        }
    }

    #[test]
    fn graphics_has_the_renderer_and_vsync_and_sound_has_the_sound_options() {
        let game = game_with(&[], &[THREE_D, SPEAKERS]);
        let settings = loader::settings_from_arguments(&game, &[]);
        let graphics = rows(&game, &settings, Tab::Graphics);
        assert_eq!(graphics[..6], [Row::Scale, Row::Drawing, Row::Display, Row::Msaa, Row::Renderer, Row::Vsync]);
        // The original's sound options in the order of `SOUND_PAGE`, then the speaker test.
        let sound = rows(&game, &settings, Tab::Sound);
        assert_eq!(sound[..3], [Row::Mod(0), Row::Mod(1), Row::SpeakerTest]);
        // No mod puts a row on Advanced, but skipping the launcher is always there.
        let advanced = rows(&game, &settings, Tab::Advanced);
        assert_eq!(advanced[..1], [Row::SkipLauncher]);
        assert_eq!(advanced.contains(&Row::Files), XDG_OFFERED);
        assert!(tabs(&game, &settings).contains(&Tab::Advanced));
    }

    #[test]
    fn skip_launcher_is_on_the_advanced_tab_not_the_main_one() {
        let game = game_with(&[], &[VIOLENCE]);
        let settings = loader::settings_from_arguments(&game, &[]);
        assert!(!rows(&game, &settings, Tab::Main).contains(&Row::SkipLauncher));
        assert!(rows(&game, &settings, Tab::Advanced).contains(&Row::SkipLauncher));
        assert_eq!(label_of(&game, Row::SkipLauncher), "Skip launcher next time");
    }

    #[test]
    fn vsync_starts_off_and_the_row_toggles_it() {
        let game = game_with(&[], &[]);
        let mut settings = loader::settings_from_arguments(&game, &[]);
        assert!(!settings.vsync);
        assert_eq!(value_text(&game, Row::Vsync, &settings).as_deref(), Some("< Off >"));
        settings.vsync = !settings.vsync;
        assert_eq!(value_text(&game, Row::Vsync, &settings).as_deref(), Some("< On >"));
        assert!(loader::settings_from_arguments(&game, &["--vsync=on".to_string()]).vsync);
    }

    #[test]
    fn anti_aliasing_starts_off_and_the_row_steps_through_the_levels() {
        let game = game_with(&[], &[]);
        let mut settings = loader::settings_from_arguments(&game, &[]);
        assert_eq!(settings.msaa, 1);
        assert_eq!(label_of(&game, Row::Msaa), "Anti-aliasing");
        let mut shown = Vec::new();
        for _ in 0..5 {
            shown.push(value_text(&game, Row::Msaa, &settings).unwrap());
            let level = recomp_msaa::after(settings.msaa, 1);
            settings.msaa = level;
        }
        assert_eq!(shown, ["< Off >", "< 2x >", "< 4x >", "< 8x >", "< Off >"]);
        // Left from off goes round to 8x.
        assert_eq!(recomp_msaa::after(1, -1), 8);
        // `--msaa=N` rounds down to a level offered.
        assert_eq!(loader::settings_from_arguments(&game, &["--msaa=6".to_string()]).msaa, 4);
        assert!(rows(&game, &settings, Tab::Graphics).contains(&Row::Msaa));
    }

    #[test]
    fn the_hotkeys_tab_has_a_row_for_each_key() {
        let game = game_with(&[], &[]);
        let all = rows(&game, &loader::settings_from_arguments(&game, &[]), Tab::Hotkeys);
        assert_eq!(all.len(), hotkeys::HOTKEYS.len() + 1 + FOOTER_ROWS);
        assert_eq!(all[hotkeys::HOTKEYS.len()], Row::HotkeysReset);
        assert_eq!(label_of(&game, Row::Hotkey(0)), hotkeys::HOTKEYS[0].label);
    }
}
