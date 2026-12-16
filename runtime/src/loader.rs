//! Sets up guest memory and starts the game.
//!
//! The game's data sections are read from the player's own files at run time,
//! at the same addresses the recompiler used.

use crate::cpu::{Cpu, GuestFn, Host, IMPORT_BASE};
use crate::{host, pe};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

const STACK_TOP: u32 = 0x7000_0000;
const STACK_SIZE: u32 = 0x0040_0000;
const THREAD_BLOCK: u32 = 0x7ffd_0000;
/// Rust frames stand in for the guest's calls, so the host stack has to be deep.
/// On macOS the game runs on the main thread, which gets this from the linker
/// (`build.rs`).
#[cfg(not(target_os = "macos"))]
const HOST_STACK: usize = include!("host_stack.rs");

/// DLLs Windows would start before the program, dependencies first. The others
/// wait for LoadLibrary.
const STARTED_FIRST: &[&str] = &["msvcrt.dll", "msvcirt.dll", "newtoolsr.dll"];

pub struct Module {
    pub file: &'static str,
    pub base: u32,
    pub sha256: &'static str,
    /// The version players know the game by, from `recompVersionNames`, such
    /// as `GOG release 1.52e`, on the program's module. The launcher shows it.
    pub name: &'static str,
}

impl Module {
    /// `sha256` holds one hash per accepted version, separated by spaces: versions
    /// whose code is the same and only their data differs, such as the UK 1.02
    /// programs beside the German ones.
    pub fn accepts(&self, found: &str) -> bool {
        self.sha256.split(' ').any(|hash| hash == found)
    }
}

/// The name of the version in a folder or disc image that passed `check_files` or
/// `check_image`: its files match the hashes, so it's the version the program's module names.
pub(crate) fn version_in(game: &Game) -> Option<&'static str> {
    Some(game.modules.first()?.name).filter(|name| !name.is_empty())
}

/// Writes a checked file's hash to `recomp.log`, so a player's log says which
/// version they have even when it isn't a supported one. Once per file and
/// contents, since the launcher checks again whenever the folder changes.
fn log_hash(module: &Module, place: &str, size: usize, found: &str) {
    static LOGGED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    let key = format!("{place} {found}");
    let mut logged = LOGGED.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if !logged.contains(&key) {
        let verdict = if module.accepts(found) { "supported" } else { "different version" };
        crate::runlog::line(&format!("checked {} ({place}): {size} bytes, sha256 {found}, {verdict}", module.file));
        logged.push(key);
    }
}

/// Where the game's files sit on a disc: the folder holding the program, with
/// the program's own folders in its name taken off, such as `GAME/` for a disc
/// with `GAME/PROGRAM.EXE`, or "" for the disc's top.
fn image_root(game: &Game, files: &[host::disc::Entry]) -> Option<String> {
    let program = game.modules.first()?.file.to_lowercase();
    let suffix = format!("/{program}");
    let mut roots: Vec<String> = files
        .iter()
        .map(|entry| entry.path.to_lowercase())
        .filter_map(|path| if path == program { Some(String::new()) } else { path.strip_suffix(&suffix).map(|root| format!("{root}/")) })
        .collect();
    // The shallowest copy, since a disc can carry a second one deeper down.
    roots.sort_by_key(|root| root.matches('/').count());
    let root = roots.into_iter().next()?;
    // Back to the disc's spelling, for the unpacked folder's name.
    let spelled = files.iter().find(|entry| entry.path.to_lowercase().starts_with(&root)).map(|entry| entry.path[..root.len()].to_string());
    Some(spelled.unwrap_or(root))
}

/// Checks a disc image as `check_files` checks a folder, with a reason short
/// enough for the launcher. Gives where on the disc the game is.
pub(crate) fn check_image(game: &Game, image: &std::path::Path) -> Result<String, String> {
    let mut disc = host::disc::Disc::open(image).map_err(|_| "Not a disc image this can read".to_string())?;
    let files = disc.files();
    // The count tells a disc of something else from an image that couldn't be
    // read: that one has no files at all.
    let root = image_root(game, &files).ok_or_else(|| format!("Not this game's disc ({} files)", files.len()))?;
    for module in game.modules {
        let place = format!("{root}{}", module.file);
        let entry = files.iter().find(|entry| entry.path.eq_ignore_ascii_case(&place)).ok_or_else(|| format!("Not on the disc: {}", module.file))?;
        let data = disc.read(entry).map_err(|_| "The disc image is damaged".to_string())?;
        let found: String = Sha256::digest(&data).iter().map(|byte| format!("{byte:02x}")).collect();
        log_hash(module, &format!("{} : {place}", image.display()), data.len(), &found);
        if !module.accepts(&found) {
            return Err("This disc is a different version".to_string());
        }
    }
    Ok(root)
}

/// The game folder's name that every port knows: where earlier builds unpacked and
/// installed, and where a player may put the game's files by hand.
const PLAIN_FOLDER: &str = "game";

/// The folder a port unpacks, copies or installs a disc into, `<program>-game`, so that
/// ports whose programs are in one folder each keep their own.
pub(crate) fn own_folder_name() -> String {
    format!("{}-game", host::launcher::program_name())
}

/// Where a disc's files go under `base`, and whether they're there already: the port's own
/// folder, or a `game` that `holds` them, which stays in use, with its saves.
fn game_copy(base: &std::path::Path, holds: impl Fn(&std::path::Path) -> bool) -> (std::path::PathBuf, bool) {
    let own = base.join(own_folder_name());
    match [own.clone(), base.join(PLAIN_FOLDER)].into_iter().find(|folder| holds(folder)) {
        Some(copy) => (copy, true),
        None => (own, false),
    }
}

/// `game_copy` beside the program (or in the XDG data folder, when the player chose it).
/// `--install-dir=DIR` makes DIR the one place instead, as Drakan's does (zones: a folder
/// of their own each).
fn disc_place(holds: impl Fn(&std::path::Path) -> bool) -> (std::path::PathBuf, bool) {
    match std::env::args().find_map(|argument| argument.strip_prefix("--install-dir=").map(std::path::PathBuf::from)) {
        Some(folder) => {
            let done = holds(&folder);
            (folder, done)
        }
        None => game_copy(&host::launcher::files_folder().unwrap_or_default(), holds),
    }
}

/// Unpacks a disc image that `check_image` passed beside the program (see `disc_place`),
/// unless that's done, and gives the game's folder in it. `progress` gets the bytes
/// written so far and the total.
pub(crate) fn unpack_image(game: &Game, image: &std::path::Path, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
    let root = check_image(game, image)?;
    let inside = |target: &std::path::Path| target.join(root.trim_end_matches('/')).display().to_string();
    let (target, done) = disc_place(|folder| check_files(game, &inside(folder)).is_ok());
    if !done {
        if target.exists() {
            return Err(format!("{} is in the way: it holds other files. Move or delete it.", target.display()));
        }
        host::disc::unpack(image, &target, progress)?;
    }
    Ok(inside(&target))
}

/// What starting from FAKK 2's CD (an image, a drive or a folder) needs: it's installed
/// beside the program (`host::cd_install`, `disc_place`), with the 1.02 patch for
/// programs the CD's setup doesn't have. `None` for a place that isn't the CD.
pub(crate) enum FromCd {
    /// A folder already holds a whole install: that folder.
    Installed(String),
    /// To install at start; whether the patch is still needed for it.
    Ready { needs_patch: bool },
    /// The CD, but it can't be used: why.
    Problem(String),
    /// The picked patch isn't one the install can use: why.
    BadPatch(String),
}

pub(crate) fn from_cd(game: &Game, place: &str, patch: &str) -> Option<FromCd> {
    let setup = match host::cd_install::read_setup(game, std::path::Path::new(place))? {
        Ok(setup) => setup,
        Err(problem) => return Some(FromCd::Problem(problem)),
    };
    let (target, done) = disc_place(|folder| check_files(game, &folder.display().to_string()).is_ok());
    if done {
        return Some(FromCd::Installed(target.display().to_string()));
    }
    if target.exists() {
        return Some(FromCd::Problem(format!("{} is in the way: it holds other files. Move or delete it.", target.display())));
    }
    if !patch.is_empty() {
        if let Err(problem) = host::cd_install::read_patch(game, &patch_file(place, patch)) {
            return Some(FromCd::BadPatch(problem));
        }
    }
    Some(FromCd::Ready { needs_patch: setup.needs_patch() && patch.is_empty() })
}

/// Installs the game from FAKK 2's CD at `place` (see `from_cd`) and gives the folder
/// it's in. `language` picks the pack installed as `fakk/pak1.pk3`.
pub(crate) fn install_from_cd(game: &Game, place: &str, patch: &str, language: &str, progress: &mut dyn FnMut(u64, u64) -> bool) -> Result<String, String> {
    let setup = host::cd_install::read_setup(game, std::path::Path::new(place)).ok_or_else(|| format!("{place} isn't the game's CD"))??;
    let (target, done) = disc_place(|folder| check_files(game, &folder.display().to_string()).is_ok());
    let installed = target.display().to_string();
    if done {
        return Ok(installed);
    }
    if target.exists() {
        return Err(format!("{} is in the way: it holds other files. Move or delete it.", target.display()));
    }
    let patch = if patch.is_empty() { None } else { Some(host::cd_install::read_patch(game, &patch_file(place, patch))?) };
    if patch.is_none() && setup.needs_patch() {
        return Err(format!(
            "This CD's programs aren't version 1.02. Download the {} from https://www.{} and add it in the launcher, or start with --add-patch=FILE.",
            host::cd_install::PATCH_NAME,
            host::cd_install::DOWNLOAD
        ));
    }
    host::cd_install::install(game, &setup, patch.as_ref(), language, &target, progress)?;
    crate::runlog::line(&format!("installed from the CD {place} into {installed}"));
    check_files(game, &installed)?;
    Ok(installed)
}

/// The patch file `--add-patch=FILE` names: a name by itself may also be beside the
/// CD's place, or in the folder the port was started in.
pub(crate) fn patch_file(place: &str, file: &str) -> std::path::PathBuf {
    let path = std::path::PathBuf::from(file);
    if path.exists() || path.is_absolute() {
        return path;
    }
    let beside = std::path::Path::new(place).parent().map(|folder| folder.join(file));
    beside.filter(|path| path.exists()).unwrap_or(path)
}

/// The drive behind a read-only folder that is a mounted CD or DVD, read like a disc image.
pub(crate) fn disc_drive(folder: &std::path::Path) -> Option<std::path::PathBuf> {
    (folder.is_dir() && !host::disc::is_writable(folder)).then(|| host::disc::drive_of(folder)).flatten()
}

/// A game folder that can't be written to, such as a mounted CD or DVD, is copied beside
/// the program (see `disc_place`), since the game writes its saves and settings beside its
/// files. Gives the folder to use: the copy, or `folder` itself when it's writable.
pub(crate) fn copy_read_only(game: &Game, folder: &str, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
    let path = std::path::Path::new(folder);
    if !path.is_dir() || host::disc::is_writable(path) {
        return Ok(folder.to_string());
    }
    let (target, done) = disc_place(|copy| check_files(game, &copy.display().to_string()).is_ok());
    let copy = target.display().to_string();
    if done {
        return Ok(copy);
    }
    if target.exists() {
        return Err(format!("{folder} can't be written to, and {copy} is in the way of a copy: it holds other files. Move or delete it."));
    }
    host::disc::copy_folder(path, &target, progress)?;
    Ok(copy)
}

pub struct Game {
    pub title: &'static str,
    /// The release, from the generated repo's `VERSION` file, such as `0.5-beta`.
    pub version: &'static str,
    pub needs: &'static str,
    pub command: &'static str,
    /// Command-line switches, the guest address each sets to 1, and its label.
    pub switches: &'static [(&'static str, u32, &'static str)],
    /// The renderers the launcher offers, from `recompRenderers`: the game's own switch that
    /// picks each, and its label. The first is the default.
    pub renderers: &'static [(&'static str, &'static str)],
    /// The languages the launcher offers, from `recompLanguages`, the same way.
    pub languages: &'static [(&'static str, &'static str)],
    /// Mods with a row in the launcher. Mods not listed are always on.
    pub mods: &'static [ModRow],
    /// Mods' checks of the chosen folder and settings (`//! launcher-check:`),
    /// whose warnings the launcher shows.
    pub checks: &'static [LauncherCheck],
    pub modules: &'static [Module],
    pub table: &'static [(u32, GuestFn)],
    pub icon: &'static [u8],
    /// CD music files, from `recompMusic`: see `host::State::music`.
    pub music: &'static [(&'static str, u32, u32)],
    /// Registry strings the game expects from its installer, from
    /// `recompRegistry`: the key and name, and the text.
    pub registry: &'static [(&'static str, &'static str)],
    /// The volume label of the game's CD, from `recompCd`. With one, the game
    /// finds a CD drive D: with that label, which is the game folder.
    pub cd: &'static str,
    /// The launcher's look, from `launcherTheme` in port.json, as
    /// `name=value` pairs split by `;`: see `host::launcher::Theme`. Empty is
    /// the plain look.
    pub theme: &'static str,
}

/// A program with no console would otherwise end without a word, so a crash
/// goes into `<program>.log` and tells the player.
fn report_crashes(title: &'static str) {
    std::panic::set_hook(Box::new(move |information| {
        let text = format!("{title} stopped with an error:\n\n{information}");
        let backtrace = std::backtrace::Backtrace::force_capture();
        crate::runlog::line(&format!("\n{text}\n\nbacktrace:\n{backtrace}"));
        let text = match crate::runlog::path() {
            Some(path) => format!("{text}\n\nPlease send this file with your report:\n{}", path.display()),
            None => text,
        };
        if crate::runlog::automated() {
            eprintln!("{text}");
        } else {
            host::video::show_error(title, &text);
        }
    }));
}

#[cfg(test)]
mod crash_tests;
#[cfg(test)]
mod folder_tests;

/// Without a path, the game folder is `<program>-game` or `game` here or beside the
/// program, or else this folder or the program's own, for a build copied in with the game's
/// files.
pub(crate) fn default_folder(game: &Game) -> String {
    let program = std::env::current_exe().ok().and_then(|path| Some(path.parent()?.to_path_buf()));
    // With the XDG folders chosen, an unpacked disc is in the data folder.
    let bases = [Some(std::path::PathBuf::new()), program.clone(), host::launcher::files_folder()];
    let own = own_folder_name();
    let mut places: Vec<std::path::PathBuf> = bases.into_iter().flatten().flat_map(|base| [base.join(&own), base.join(PLAIN_FOLDER)]).collect();
    places.push(std::path::PathBuf::from("."));
    places.extend(program);
    let first_file = game.modules[0].file;
    let found = places.iter().map(|place| place.to_string_lossy().to_string()).find(|place| find_file(place, first_file).is_some());
    found.unwrap_or(own)
}

/// Checks the files the code was recompiled from, before anything starts.
pub(crate) fn check_files(game: &Game, folder: &str) -> Result<(), String> {
    let mut missing = Vec::new();
    let mut different = Vec::new();
    for module in game.modules {
        match find_file(folder, module.file) {
            None => missing.push(module.file),
            Some(path) => {
                let file = std::fs::read(&path).unwrap_or_default();
                let found: String = Sha256::digest(&file).iter().map(|byte| format!("{byte:02x}")).collect();
                log_hash(module, &path.display().to_string(), file.len(), &found);
                if !module.accepts(&found) {
                    different.push(module.file);
                }
            }
        }
    }
    if missing.is_empty() && different.is_empty() {
        return Ok(());
    }
    let absolute = std::fs::canonicalize(folder).map_or(folder.to_string(), |path| path.display().to_string());
    let mut text = format!("{} can't start, because of the files in this folder:\n{absolute}\n", game.title);
    if !missing.is_empty() {
        text.push_str(&format!("\nMissing: {}\n", missing.join(", ")));
    }
    if !different.is_empty() {
        text.push_str(&format!("\nFrom a different version: {}\n", different.join(", ")));
    }
    text.push_str(&format!(
        "\n{} needs {}.\n\nPut this program in the game's folder, or put the game's files in a folder named {} beside it, or start it with the folder as its argument.",
        game.title,
        game.needs,
        own_folder_name()
    ));
    Err(text)
}

fn find_file(folder: &str, name: &str) -> Option<std::path::PathBuf> {
    // A name may hold folders, such as `Z/WINZ.EXE` on a copy of a disc. Each
    // part is matched without regard to case.
    let mut path = std::path::PathBuf::from(folder);
    for part in name.split('/') {
        path = std::fs::read_dir(&path).ok()?.flatten().find(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(part)).map(|entry| entry.path())?;
    }
    Some(path)
}

fn load_images(modules: &[Module], folder: &str) -> Vec<(String, pe::Image)> {
    modules
        .iter()
        .map(|module| {
            let path = find_file(folder, module.file).unwrap_or_else(|| panic!("{} is missing from {folder}", module.file));
            let file = std::fs::read(path).expect("a game file can't be read");
            let mut image = pe::Image::parse(&file).expect("a game file isn't a 32-bit Windows program");
            image.rebase(module.base);
            // Other modules import it by its name alone, whatever folder it's in.
            (module.file.rsplit('/').next().unwrap_or(module.file).to_lowercase(), image)
        })
        .collect()
}

fn resolve(image: &pe::Image, others: &[(String, pe::Image)], cpu: &mut Cpu, known: &mut HashMap<String, u32>) {
    for import in &image.imports {
        let label = match &import.name {
            Some(name) => format!("{}!{name}", import.dll),
            None => format!("{}!#{}", import.dll, import.ordinal),
        };
        let export = others.iter().find(|(file, _)| *file == import.dll).and_then(|(_, other)| {
            other.exports.iter().find(|e| match &import.name {
                Some(name) => e.name.as_deref() == Some(name),
                None => e.ordinal == import.ordinal,
            })
        });
        let address = match export {
            Some(export) => export.address,
            None => *known.entry(label.clone()).or_insert_with(|| {
                let key = import.name.clone().unwrap_or_else(|| format!("#{}", import.ordinal));
                let function = host::find(&import.dll, &key);
                cpu.imports.push(Host { name: label.clone(), function });
                IMPORT_BASE + cpu.imports.len() as u32 - 1
            }),
        };
        cpu.w32(import.slot, address);
    }
}

fn start(game: &'static Game, folder: String, switches: Vec<bool>, mods: Vec<usize>, command: &'static str) {
    let table = game.table;
    let images = load_images(game.modules, &folder);
    let mut cpu = Cpu {
        eax: 0, ecx: 0, edx: 0, ebx: 0, esp: STACK_TOP - 0x100, ebp: 0, esi: 0, edi: 0,
        cf: false, zf: false, sf: false, of: false, df: false, parity: 1,
        fs_base: THREAD_BLOCK,
        st: [0.0; 8], top: 0, c0: false, c1: false, c2: false, c3: false, fpu_control: 0x27f,
        memory: crate::sys::reserve_memory(),
        functions: table.iter().copied().collect(),
        imports: Vec::new(),
        host: Box::new(host::State::new(&folder)),
        trace: std::env::var_os("RECOMP_TRACE").is_some(),
        trace_filter: std::env::var("RECOMP_TRACE").ok().filter(|value| value != "1"),
        watched: HashMap::new(),
        watch_counts: HashMap::new(),
        profiling: false,
        hits: HashMap::new(),
        error_function: None,
    };
    crate::sys::protect_null_page(cpu.memory);
    // Where guest memory and the runtime's state lie, for a crash report's addresses.
    println!(
        "memory: guest {:p} to {:p}, the game thread's host heap at {:p}",
        cpu.memory,
        cpu.memory.wrapping_add(1 << 32),
        &*cpu.host as *const host::State
    );
    let errors = cpu.host.script.steps.front().and_then(|step| step.strip_prefix("errors:").map(str::to_string));
    if let Some(address) = errors {
        cpu.host.script.steps.pop_front();
        cpu.error_function = u32::from_str_radix(&address, 16).ok();
        cpu.profiling = true;
    }
    // A script can name a DLL with a `watch:` first step, to log its exports.
    let watched = cpu.host.script.steps.front().and_then(|step| step.strip_prefix("watch:").map(str::to_string));
    if let Some(watched) = watched {
        cpu.host.script.steps.pop_front();
        for (name, image) in &images {
            if *name == watched.to_lowercase() {
                for export in &image.exports {
                    cpu.watched.insert(export.address, export.name.clone().unwrap_or_default());
                }
            }
        }
    }
    for (_, image) in &images {
        unsafe { std::ptr::copy_nonoverlapping(image.memory.as_ptr(), cpu.memory.add(image.base as usize), image.memory.len()) };
    }
    let mut known = HashMap::new();
    for (_, image) in &images {
        resolve(image, &images, &mut cpu, &mut known);
    }
    for ((_, address, _), on) in game.switches.iter().zip(switches) {
        if on {
            cpu.w32(*address, 1);
        }
    }
    cpu.w32(THREAD_BLOCK, 0xffff_ffff); // No exception handlers yet.
    cpu.w32(THREAD_BLOCK + 4, STACK_TOP);
    cpu.w32(THREAD_BLOCK + 8, STACK_TOP - STACK_SIZE);
    cpu.w32(THREAD_BLOCK + 0x18, THREAD_BLOCK);

    println!("{} modules loaded, {} functions, {} imports for the runtime", images.len(), table.len(), cpu.imports.len());
    if let Ok(path) = std::env::var("RECOMP_IMPORTS") {
        let missing: Vec<&str> = cpu.imports.iter().filter(|host| host.function.is_none()).map(|host| host.name.as_str()).collect();
        let _ = std::fs::write(path, missing.join("\n"));
    }
    cpu.host.title = game.title;
    cpu.host.command = command;
    cpu.host.icon = game.icon;
    cpu.host.music = game.music;
    cpu.host.cd = game.cd;
    cpu.host.registry = host::registry::Registry::load(&cpu.host.folder, game.registry);
    cpu.host.mod_choices = game.mods.iter().zip(mods).map(|(row, chosen)| (row.file, chosen)).collect();
    let entry = images[0].1.entry;
    for (name, image) in images {
        let size = image.memory.len() as u32;
        let pristine = image.is_dll.then(|| cpu.bytes(image.base, size).to_vec());
        cpu.host.modules.push(host::LoadedModule {
            name,
            base: image.base,
            entry: image.entry,
            exports: image.exports,
            started: !image.is_dll, // The program's entry point runs last, below.
            size,
            pristine,
            freed: false,
        });
    }
    for name in STARTED_FIRST {
        if let Some(index) = cpu.host.modules.iter().position(|module| module.name == *name) {
            cpu.start_module(index);
        }
    }
    cpu.push(0); // Returning from here ends the game.
    cpu.call(entry);
    println!("the game's entry point returned");
}

/// What the player chose, on the command line or in the launcher.
pub struct Settings {
    pub folder: String,
    /// How many times 640x480 3D is drawn at, from 1 to 6.
    pub scale: u32,
    pub fullscreen: bool,
    /// Whether each picture waits for the display's refresh, so none is torn.
    pub vsync: bool,
    /// Anti-aliasing of the game's OpenGL frame (`recomp_msaa`): samples per pixel, 1 (off), 2, 4 or 8.
    pub msaa: i32,
    /// Whether Glide is drawn by the processor instead of the graphics card.
    pub processor: bool,
    /// Anisotropic filtering on the graphics card: 1 (off), 2, 4, 8 or 16.
    pub anisotropy: u32,
    /// Whether settings, `recomp.log` and unpacked discs go to the XDG folders (Linux).
    pub xdg: bool,
    /// Whether later starts go straight into the game, past the launcher.
    pub skip_launcher: bool,
    /// One for each of the game's switches.
    pub switches: Vec<bool>,
    /// An index into the game's renderers.
    pub renderer: usize,
    /// An index into the game's languages.
    pub language: usize,
    /// One for each of the game's mod rows: the chosen value's index (0 is Off).
    pub mods: Vec<usize>,
    /// The CD the language packs come from (`host::language_pack`): a folder or an image.
    pub language_disc: String,
    /// The chosen pack's code, such as `ENU`, or empty for the installed language.
    pub language_pack: String,
    /// The 1.02 patch file the player added (`--add-patch=FILE`, or the launcher's
    /// row), for an install from a CD whose programs aren't 1.02
    /// (`host::cd_install`). Empty for none. Not kept: once installed, it isn't needed.
    pub patch: String,
}

/// What a mod's launcher check is told: the chosen game folder, and the
/// chosen text language's label, such as `English` (empty for a game with
/// no language list).
pub struct Choices<'a> {
    pub folder: &'a std::path::Path,
    pub language: &'a str,
}

/// A mod's check of the launcher's choices: two short lines of warning, or
/// `None` when all is well.
pub type LauncherCheck = fn(&Choices) -> Option<[String; 2]>;

/// The first warning any of the game's checks gives for these settings.
pub fn check_choices(game: &Game, settings: &Settings) -> Option<[String; 2]> {
    let language = game.languages.get(settings.language).map_or("", |(_, label)| *label);
    let choices = Choices { folder: std::path::Path::new(&settings.folder), language };
    game.checks.iter().find_map(|check| check(&choices))
}

/// A mod's row in the launcher: the file in `mods/`, its label, the values it
/// steps through (`Off`, `On` for an On/Off row), the index it starts with,
/// and whether it's on the launcher's advanced page.
pub struct ModRow {
    pub file: &'static str,
    pub label: &'static str,
    pub values: &'static [&'static str],
    pub default: usize,
    pub advanced: bool,
    /// Not shown in the launcher (`//! setting-choice:`): changed in the game
    /// with `host::set_mod_choice`, kept with the launcher's settings.
    pub hidden: bool,
}

impl ModRow {
    /// A value's index, from its name (ignoring case) or its number.
    pub fn find(&self, value: &str) -> Option<usize> {
        let value = value.trim();
        self.values.iter().position(|name| name.eq_ignore_ascii_case(value)).or_else(|| value.parse().ok().filter(|&at| at < self.values.len()))
    }
}

/// The renderer or language named by a label or a switch, ignoring case.
pub fn find_choice(choices: &[(&str, &str)], name: &str) -> Option<usize> {
    choices.iter().position(|(switch, label)| label.eq_ignore_ascii_case(name) || switch.eq_ignore_ascii_case(name))
}

/// The game's command line, with the chosen renderer's and language's switches in place of
/// any others from those lists.
fn command_with_choices(game: &Game, settings: &Settings) -> String {
    let lists = [(game.renderers, settings.renderer), (game.languages, settings.language)];
    let listed = |word: &str| lists.iter().any(|(list, _)| list.iter().any(|(switch, _)| switch.eq_ignore_ascii_case(word)));
    let mut words: Vec<&str> = game.command.split_whitespace().filter(|word| !listed(word)).collect();
    for (list, index) in lists {
        if let Some((chosen, _)) = list.get(index) {
            words.push(chosen);
        }
    }
    words.join(" ")
}

pub const DEFAULT_SCALE: u32 = 3;
pub const DEFAULT_ANISOTROPY: u32 = 16;

/// The nearest offered anisotropy at or below `wanted`: 1 (off), 2, 4, 8 or 16.
pub fn anisotropy_step(wanted: u32) -> u32 {
    [16, 8, 4, 2].into_iter().find(|&step| wanted >= step).unwrap_or(1)
}

/// Reads `[folder] [--scale=N] [--fullscreen] [--vsync=on|off] [--drawing=processor|card] [--renderer=NAME] [--language=NAME]
/// [--mod-off=NAME] [--mod-on=NAME] [--mod=NAME:VALUE] [--play] [game switches]`. `--mod-off` picks a row's
/// first value and `--mod-on` its second; `--mod=` takes a value's name or number.
pub(crate) fn settings_from_arguments(game: &Game, arguments: &[String]) -> Settings {
    let has = |wanted: &str| arguments.iter().any(|argument| argument.eq_ignore_ascii_case(wanted));
    let scale = arguments.iter().find_map(|argument| argument.strip_prefix("--scale=")?.parse().ok());
    let scale = scale.or_else(|| std::env::var("RECOMP_SCALE").ok()?.parse().ok());
    Settings {
        folder: arguments.iter().find(|argument| !argument.starts_with("--")).cloned().unwrap_or_else(|| default_folder(game)),
        scale: scale.unwrap_or(DEFAULT_SCALE).clamp(1, 6),
        fullscreen: has("--fullscreen"),
        // Off unless asked or saved (user, 2026-12-11, with the launcher's VSync row). Every
        // earlier save wrote `vsync=1`, so those players keep On.
        vsync: has("--vsync=on"),
        msaa: recomp_msaa::from_arguments(arguments).unwrap_or(1),
        processor: has("--drawing=processor"),
        anisotropy: arguments.iter().find_map(|argument| argument.strip_prefix("--anisotropy=")?.parse().ok()).map_or(DEFAULT_ANISOTROPY, anisotropy_step),
        xdg: host::launcher::xdg_on(),
        skip_launcher: false,
        switches: game.switches.iter().map(|(name, _, _)| has(name)).collect(),
        renderer: arguments.iter().find_map(|argument| find_choice(game.renderers, argument.strip_prefix("--renderer=")?)).unwrap_or(0),
        language: arguments.iter().find_map(|argument| find_choice(game.languages, argument.strip_prefix("--language=")?)).unwrap_or(0),
        mods: game.mods.iter().map(|row| mod_from_arguments(row, arguments).unwrap_or(row.default)).collect(),
        language_disc: arguments.iter().find_map(|argument| argument.strip_prefix("--language-disc=")).unwrap_or_default().to_string(),
        language_pack: arguments.iter().find_map(|argument| argument.strip_prefix("--language-pack=")).unwrap_or_default().to_uppercase(),
        patch: arguments.iter().find_map(|argument| argument.strip_prefix("--add-patch=")).unwrap_or_default().to_string(),
    }
}

/// The value a command line chose for a mod row, if it named the row.
pub fn mod_from_arguments(row: &ModRow, arguments: &[String]) -> Option<usize> {
    let named = |prefix: &str| arguments.iter().any(|argument| argument.strip_prefix(prefix).is_some_and(|name| name.eq_ignore_ascii_case(row.file)));
    let chosen = arguments.iter().find_map(|argument| {
        let (file, value) = argument.strip_prefix("--mod=")?.split_once(':')?;
        file.eq_ignore_ascii_case(row.file).then(|| row.find(value)).flatten()
    });
    chosen.or(if named("--mod-off=") { Some(0) } else if named("--mod-on=") { Some(1) } else { None })
}

/// Splits off the game's own console commands: Quake's engines take
/// `+map fakkhouse +set name value` on their command line, everything from the
/// first `+` on (`--` options there are still the port's).
fn split_game_commands(arguments: Vec<String>) -> (Vec<String>, Vec<String>) {
    let Some(first) = arguments.iter().position(|argument| argument.starts_with('+')) else { return (arguments, Vec::new()) };
    let (mut own, game) = (arguments[..first].to_vec(), &arguments[first..]);
    own.extend(game.iter().filter(|argument| argument.starts_with("--")).cloned());
    (own, game.iter().filter(|argument| !argument.starts_with("--")).cloned().collect())
}

/// Fills `{desktop-width}` and `{desktop-height}` in a command line with the
/// display's size, so the game draws at the screen's own resolution (1920x1080
/// without a display). The display is asked only when the command wants it.
fn with_desktop_size(command: &str, desktop: impl FnOnce() -> Option<(i32, i32)>) -> String {
    if !command.contains("{desktop-") {
        return command.to_string();
    }
    let (width, height) = desktop().unwrap_or((1920, 1080));
    command.replace("{desktop-width}", &width.to_string()).replace("{desktop-height}", &height.to_string())
}

/// Whether the engine's saved settings (`fakk/config.cfg`) hold a video mode: an
/// `r_mode` line, and for `r_mode -1` (a custom size) the size too. The game's
/// Video menu saves its choice there.
fn saved_resolution(config: &str) -> bool {
    let value = |name: &str| {
        config.lines().find_map(|line| {
            let (key, value) = line.trim().strip_prefix("seta ")?.split_once(' ')?;
            key.eq_ignore_ascii_case(name).then(|| value.trim().trim_matches('"').to_string())
        })
    };
    match value("r_mode").and_then(|mode| mode.parse::<i32>().ok()) {
        Some(-1) => value("r_customwidth").is_some() && value("r_customheight").is_some(),
        Some(_) => true,
        None => false,
    }
}

/// The command line's `{resolution}`: the screen's size as `r_mode -1` with a custom
/// width and height on the first start, nothing once the game has a saved one, so the
/// Video menu's choice is kept (user, 2026-12-06). Then the desktop size is filled in.
fn with_resolution(command: &str, saved: bool, desktop: impl FnOnce() -> Option<(i32, i32)>) -> String {
    let size = if saved { "" } else { "+set r_mode -1 +set r_customwidth {desktop-width} +set r_customheight {desktop-height}" };
    let command = command.replace("{resolution}", size);
    with_desktop_size(&command.split_whitespace().collect::<Vec<_>>().join(" "), desktop)
}

#[cfg(test)]
#[test]
fn a_saved_video_mode_is_found_in_the_config() {
    assert!(!saved_resolution(""));
    assert!(!saved_resolution("seta s_volume \"1.000000\"\nseta r_gamma \"1.6\""));
    assert!(saved_resolution("seta r_mode \"3\""));
    assert!(saved_resolution("seta r_customheight \"800\"\nseta r_customwidth \"1280\"\nseta r_mode \"-1\""));
    assert!(!saved_resolution("seta r_mode \"-1\""));
    assert!(!saved_resolution("seta r_mode \"-1\"\nseta r_customwidth \"1280\""));
}

#[cfg(test)]
#[test]
fn the_screen_size_is_used_only_without_a_saved_one() {
    let command = "fakk2.exe {resolution} +set com_maxfps 0";
    assert_eq!(
        with_resolution(command, false, || Some((1280, 800))),
        "fakk2.exe +set r_mode -1 +set r_customwidth 1280 +set r_customheight 800 +set com_maxfps 0"
    );
    assert_eq!(with_resolution(command, true, || panic!("no display wanted")), "fakk2.exe +set com_maxfps 0");
}

#[cfg(test)]
#[test]
fn the_desktop_size_fills_the_command_line() {
    let command = "fakk2.exe +set r_customwidth {desktop-width} +set r_customheight {desktop-height}";
    assert_eq!(with_desktop_size(command, || Some((2560, 1440))), "fakk2.exe +set r_customwidth 2560 +set r_customheight 1440");
    assert_eq!(with_desktop_size(command, || None), "fakk2.exe +set r_customwidth 1920 +set r_customheight 1080");
    assert_eq!(with_desktop_size("game.exe -x", || panic!("no display wanted")), "game.exe -x");
}

#[cfg(test)]
#[test]
fn game_commands_are_split_from_the_ports_options() {
    let words = |text: &str| text.split(' ').map(String::from).collect::<Vec<_>>();
    let (own, game) = split_game_commands(words("/games/fakk2 --window +map fakkhouse --play +set developer 1"));
    assert_eq!(own, words("/games/fakk2 --window --play"));
    assert_eq!(game, words("+map fakkhouse +set developer 1"));
    assert_eq!(split_game_commands(words("--window")), (words("--window"), Vec::new()));
}

/// Runs the game with a host stack deep enough for its calls.
pub fn run(game: &'static Game) {
    let (arguments, game_commands) = split_game_commands(std::env::args().skip(1).collect());
    host::launcher::choose_folders(game, &arguments);
    crate::runlog::start(game.title, game.version, || host::launcher::settings_folder(game));
    report_crashes(game.title);
    let mut settings = settings_from_arguments(game, &arguments);
    host::launcher::snapshot(game, &settings);
    // `--speaker-test` plays on each speaker instead of starting the game.
    if arguments.iter().any(|argument| argument.eq_ignore_ascii_case("--speaker-test")) {
        std::process::exit(host::launcher::speaker_test(game));
    }
    // The port's keys as the player set them, with or without the launcher.
    host::launcher::load_hotkeys(game);
    if host::launcher::wanted(&arguments) {
        // The launcher guesses no folder: it shows the one saved last time, or none to choose.
        if !arguments.iter().any(|argument| !argument.starts_with("--")) {
            settings.folder = String::new();
        }
        // A player starts in fullscreen unless they chose a window before
        // (the saved setting wins) or asked for one with `--window`.
        settings.fullscreen = !arguments.iter().any(|argument| argument == "--window");
        if host::launcher::skipped(game, &arguments, &mut settings) {
            // Straight into the game with the saved settings.
        } else {
            match host::launcher::show(game, settings) {
                host::launcher::Outcome::Start(chosen) => settings = chosen,
                host::launcher::Outcome::Quit => std::process::exit(0),
                host::launcher::Outcome::Unavailable(unchanged) => settings = unchanged,
            }
        }
    }
    // The graphics code reads these when the game opens its window.
    std::env::set_var("RECOMP_SCALE", settings.scale.to_string());
    if settings.fullscreen {
        std::env::set_var("RECOMP_FULLSCREEN", "1");
    }
    // Only ever set: the player's own RECOMP_NO_VSYNC wins, as it does for tests.
    if !settings.vsync {
        std::env::set_var("RECOMP_NO_VSYNC", "1");
    }
    if std::env::var_os("RECOMP_ANISOTROPY").is_none() {
        std::env::set_var("RECOMP_ANISOTROPY", settings.anisotropy.to_string());
    }
    // The same way: a scripted run's own RECOMP_MSAA wins.
    if std::env::var_os("RECOMP_MSAA").is_none() {
        std::env::set_var("RECOMP_MSAA", settings.msaa.to_string());
    }
    // The player's own RECOMP_GLIDE wins, as it does for tests.
    if settings.processor && std::env::var_os("RECOMP_GLIDE").is_none() {
        std::env::set_var("RECOMP_GLIDE", "cpu");
    }
    let cache = host::launcher::files_folder().unwrap_or_else(|| std::path::PathBuf::from("."));
    if let Err(problem) = host::language_pack::choose(&settings.language_disc, &settings.language_pack, &cache) {
        // The installed language still works, so the game starts with it.
        crate::runlog::line(&format!("language pack not used: {problem}"));
        println!("language pack not used: {problem}");
    }
    let command = command_with_choices(game, &settings);
    let Settings { mut folder, switches, mods, patch, language_pack, .. } = settings;
    // A mounted CD or DVD stands for its drive, unless the game runs from it as it is.
    if check_files(game, &folder).is_err() {
        if let Some(drive) = disc_drive(std::path::Path::new(&folder)) {
            folder = drive.display().to_string();
        }
    }
    // A folder that holds only a disc image stands for that image.
    if std::path::Path::new(&folder).is_dir() && check_files(game, &folder).is_err() {
        if let Some(image) = host::disc::image_in(std::path::Path::new(&folder)) {
            folder = image.display().to_string();
        }
    }
    // The game's CD (an image, a drive or a copy) with no launcher to install from it.
    if check_files(game, &folder).is_err() && from_cd(game, &folder, &patch).is_some() {
        match install_from_cd(game, &folder, &patch, &language_pack, &mut |_, _| true) {
            Ok(installed) => folder = installed,
            Err(problem) => {
                crate::runlog::line(&problem);
                host::video::show_error(game.title, &format!("{} can't install from this CD:\n{folder}\n\n{problem}", game.title));
                std::process::exit(1);
            }
        }
    }
    // A disc image given on the command line, with no launcher to unpack it.
    if host::disc::is_image(std::path::Path::new(&folder)) {
        match unpack_image(game, std::path::Path::new(&folder), &mut |_, _| {}) {
            Ok(unpacked) => folder = unpacked,
            Err(problem) => {
                host::video::show_error(game.title, &format!("{} can't use this disc image:\n{folder}\n\n{problem}.\n\n{} needs {}.", game.title, game.title, game.needs));
                std::process::exit(1);
            }
        }
    }
    // A game on a disc, or anywhere else read-only, with no launcher to copy it.
    if check_files(game, &folder).is_ok() {
        match copy_read_only(game, &folder, &mut |_, _| {}) {
            Ok(copied) => folder = copied,
            Err(problem) => {
                host::video::show_error(game.title, &problem);
                std::process::exit(1);
            }
        }
    }
    // The game folder is final here, so its saved settings can say whether the player has a resolution.
    let saved = std::fs::read(std::path::Path::new(&folder).join("fakk").join("config.cfg"))
        .map_or(false, |bytes| saved_resolution(&String::from_utf8_lossy(&bytes)));
    let mut command = with_resolution(&command, saved, host::video::desktop_size);
    for word in &game_commands {
        command.push(' ');
        command.push_str(word);
    }
    let command: &'static str = Box::leak(command.into_boxed_str());
    crate::runlog::line(&format!("game folder: {folder}\ncommand: {command}"));
    if let Err(text) = check_files(game, &folder) {
        crate::runlog::line(&text);
        host::video::show_error(game.title, &text);
        std::process::exit(1);
    }
    // SDL's Cocoa window has to be on the main thread.
    #[cfg(target_os = "macos")]
    start(game, folder, switches, mods, command);
    #[cfg(not(target_os = "macos"))]
    {
        // Named, so that a crash report tells the game's thread from a library's.
        let thread = std::thread::Builder::new().name("game".to_string()).stack_size(HOST_STACK).spawn(move || start(game, folder, switches, mods, command));
        if thread.expect("couldn't start the game's thread").join().is_err() {
            std::process::exit(1);
        }
    }
}
