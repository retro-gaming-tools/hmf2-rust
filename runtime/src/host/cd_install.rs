//! Installs FAKK 2 from its CD, as the CD's setup would, into `<program>-game`
//! beside the port, so a player needs no Windows install first.
//!
//! The CD's setup (`INSTALL/DATA1.HDR`, InstallShield 6) has the programs and the
//! Miles files in its cabinets, and the big packs beside them: `INSTALL/FAKK/PAK0.PK3`,
//! one `INSTALL/FAKK/<CODE>/PAK1.PK3` per language, and the two `.cfg` files. The
//! Europe CD's cabinets hold the 1.02 programs the port was made from; the German
//! CD's hold the 1.02 DLLs but another `fakk2.exe` (1,744,384 bytes), and the US and
//! Argentine CDs' hold 1.00. A CD of one language (those two and the Russian one) has
//! its pack as `INSTALL/FAKK/PAK1.PK3`; the Russian CD also has a `PAK2.PK3`. A program
//! that isn't 1.02 comes from the patch the player adds instead: the UK patch 1.02
//! (`hmf2uk102.zip`) or the US one (`fakk2p2.zip`), as the zip, the program in it, or
//! that unpacked; the port accepts both patches' programs. A patch also adds its
//! `pak2.pk3` and `autoexec.cfg`, as it would.
//!
//! The CD can be an image, a drive or a folder (a mounted CD, or a copy). Nothing
//! is written outside the target, and the target takes its name only when the
//! install is whole.

use super::{disc, installshield6 as setup, mscab, unzip};
use crate::loader::{Game, Module};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// Where players get the patch, shown in the launcher (user, 2026-11-28).
pub const DOWNLOAD: &str = "patches-scrolls.de/patch/2005/7/25920";
/// What the launcher asks for.
pub const PATCH_NAME: &str = "UK or US patch 1.02 (hmf2uk102.zip or fakk2p2.zip)";

/// The setup's tables, on the CD.
const HEADER: &str = "INSTALL/DATA1.HDR";
/// The files beside the cabinets, where they go, and whether every CD has them
/// (the game writes a missing `.cfg`, and only the Russian CD has a `PAK2.PK3`).
const BESIDE: [(&str, &str, bool); 4] = [
    ("INSTALL/FAKK/PAK0.PK3", "fakk/pak0.pk3", true),
    ("INSTALL/FAKK/PAK2.PK3", "fakk/pak2.pk3", false),
    ("INSTALL/FAKK/AUTOEXEC.CFG", "fakk/autoexec.cfg", false),
    ("INSTALL/FAKK/DEFAULT.CFG", "fakk/default.cfg", false),
];
/// The Miles files in the cabinets, which go to `snddrivers/` (the runtime answers
/// Miles itself, but an install has them).
const SOUND: [&str; 10] = ["Mss32.dll", "Mp3dec.asi", "Lowpass.flt", "Reverb3.flt", "Mssa3d.m3d", "Mssa3d2.m3d", "Mssdolby.m3d", "Msseax.m3d", "Msseax2.m3d", "Mssfast.m3d"];
/// What a patch adds besides the programs, and where.
const FROM_PATCH: [(&str, &str); 2] = [("pak2.pk3", "fakk/pak2.pk3"), ("autoexec.cfg", "fakk/autoexec.cfg")];
/// The biggest cabinet or patch file read whole: FAKK 2's are 0.7-3 MB.
const BIGGEST_PART: u64 = 64 << 20;

/// A file on the CD: its path (`/` between the parts, as the CD spells it) and size.
#[derive(Clone, Debug)]
struct CdFile {
    path: String,
    size: u64,
    /// Where it is, for a CD in a folder.
    on_disk: Option<PathBuf>,
}

/// The CD's files, in an image (or a drive, read like one) or in a folder.
pub struct Cd {
    /// The image, for one; else the folder.
    place: PathBuf,
    files: Vec<CdFile>,
}

impl Cd {
    fn open(place: &Path) -> Option<Cd> {
        if disc::is_image(place) {
            let mut opened = disc::Disc::open(place).ok()?;
            let files = opened.files().into_iter().map(|entry| CdFile { path: entry.path, size: entry.size, on_disk: None }).collect();
            return Some(Cd { place: place.to_path_buf(), files });
        }
        if !place.is_dir() {
            return None;
        }
        let mut files = Vec::new();
        list(place, "", 0, &mut files);
        Some(Cd { place: place.to_path_buf(), files })
    }

    fn find(&self, path: &str) -> Option<&CdFile> {
        self.files.iter().find(|file| file.path.eq_ignore_ascii_case(path))
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let file = self.find(path).ok_or_else(|| format!("The CD has no {path}"))?;
        if file.size > BIGGEST_PART {
            return Err(format!("{path} on the CD is too big"));
        }
        let mut out = Vec::new();
        self.reader(file)?.read_to_end(&mut out).map_err(|error| format!("{path} on the CD can't be read: {error}"))?;
        Ok(out)
    }

    fn reader(&self, file: &CdFile) -> Result<Box<dyn Read>, String> {
        let failed = |error: String| format!("{} on the CD can't be read: {error}", file.path);
        if let Some(path) = &file.on_disk {
            return Ok(Box::new(std::fs::File::open(path).map_err(|error| failed(error.to_string()))?));
        }
        let mut opened = disc::Disc::open(&self.place).map_err(failed)?;
        let entry = opened.files().into_iter().find(|entry| entry.path == file.path).ok_or_else(|| failed("it's gone".into()))?;
        Ok(Box::new(opened.open_entry(&entry)))
    }
}

/// Every file under `folder`, a few folders deep (the CD's are at most three).
fn list(folder: &Path, prefix: &str, depth: usize, found: &mut Vec<CdFile>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
        let Ok(meta) = std::fs::metadata(entry.path()) else { continue };
        if meta.is_dir() {
            if depth < 4 {
                list(&entry.path(), &path, depth + 1, found);
            }
        } else {
            found.push(CdFile { path, size: meta.len(), on_disk: Some(entry.path()) });
        }
    }
}

fn sha256(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn base_name(file: &str) -> &str {
    file.rsplit('/').next().unwrap_or(file)
}

/// The CD's setup, read: its file list and cabinets, and which programs in it
/// are the ones the port runs.
pub struct Setup {
    cd: Cd,
    members: Vec<setup::Member>,
    /// Each cabinet's bytes, by volume (index 0 is `data1.cab`).
    cabinets: Vec<Vec<u8>>,
    /// For each of the game's modules: its bytes from the cabinets, if they're
    /// the ones the port runs.
    programs: Vec<Option<Vec<u8>>>,
}

impl Setup {
    /// Whether the CD's own programs are all the ones the port runs, so no patch is needed.
    pub fn needs_patch(&self) -> bool {
        self.programs.iter().any(Option::is_none)
    }

    /// The language codes on the CD, in `language_pack::LANGUAGES` order.
    pub fn languages(&self) -> Vec<&'static str> {
        self.packs().into_iter().map(|(code, _)| code).collect()
    }

    fn packs(&self) -> Vec<(&'static str, String)> {
        super::language_pack::packs(|place| self.cd.find(place).map(|file| file.size))
    }
}

/// Reads the CD's setup at `place`, if it's FAKK 2's: `None` for anything else.
/// An error is a FAKK 2 CD that can't be read.
pub fn read_setup(game: &Game, place: &Path) -> Option<Result<Setup, String>> {
    let cd = Cd::open(place)?;
    cd.find(HEADER)?;
    Some(read_setup_of(game, cd))
}

fn read_setup_of(game: &Game, cd: Cd) -> Result<Setup, String> {
    let header = cd.read(HEADER)?;
    let members = setup::members(&header).map_err(|problem| format!("The CD's setup can't be read: {problem}"))?;
    // FAKK 2's setup lists the game's program; another game's doesn't.
    let program = game.modules.first().map_or("", |module| base_name(module.file));
    if setup::named(&members, program).next().is_none() {
        return Err(format!("The CD's setup has no {program}: it isn't this game's"));
    }
    let volumes = members.iter().map(|member| member.volume).max().unwrap_or(0);
    let mut cabinets = Vec::new();
    for volume in 1..=volumes.min(8) {
        let name = format!("INSTALL/DATA{volume}.CAB");
        cabinets.push(if cd.find(&name).is_some() { cd.read(&name)? } else { Vec::new() });
    }
    let programs = game.modules.iter().map(|module| program_in(&members, &cabinets, module)).collect();
    Ok(Setup { cd, members, cabinets, programs })
}

/// A module's file from a setup, if one copy of it is a version the port runs.
fn program_in(members: &[setup::Member], cabinets: &[Vec<u8>], module: &Module) -> Option<Vec<u8>> {
    setup::named(members, base_name(module.file))
        .filter(|member| member.is_inside())
        .filter_map(|member| setup::read(member, cabinets.get(member.volume.checked_sub(1)? as usize)?).ok())
        .find(|data| module.accepts(&sha256(data)))
}

/// The patch's files the install takes: for each module, its bytes, then the
/// other files by where they go.
pub struct Patch {
    programs: Vec<Vec<u8>>,
    others: Vec<(&'static str, Vec<u8>)>,
}

/// Reads the patch: its zip, the program in that zip, the program alone, its
/// unpacked `Disk1` folder, or that folder's `data1.hdr`.
pub fn read_patch(game: &Game, path: &Path) -> Result<Patch, String> {
    let not_it = || format!("This isn't the {PATCH_NAME}");
    let (header, cabinets) = patch_setup(path).map_err(|problem| problem.unwrap_or_else(not_it))?;
    let members = setup::members(&header).map_err(|problem| format!("The patch's setup can't be read: {problem}"))?;
    let cabinet = |member: &setup::Member| cabinets.get(member.volume.checked_sub(1)? as usize).filter(|bytes| !bytes.is_empty());
    let mut programs = Vec::new();
    for module in game.modules {
        let name = base_name(module.file);
        let mut copies = setup::named(&members, name).filter(|member| member.is_inside()).peekable();
        if copies.peek().is_none() {
            return Err(format!("{}: it has no {name}", not_it()));
        }
        let accepted = copies.filter_map(|member| setup::read(member, cabinet(member)?).ok()).find(|data| module.accepts(&sha256(data)));
        programs.push(accepted.ok_or_else(|| format!("The patch's {name} is a different version: the port needs the {PATCH_NAME}"))?);
    }
    let mut others = Vec::new();
    for (name, place) in FROM_PATCH {
        if let Some(member) = setup::named(&members, name).find(|member| member.is_inside()) {
            let bytes = cabinet(member).ok_or_else(|| format!("The patch is missing the cabinet with {name}"))?;
            others.push((place, setup::read(member, bytes)?));
        }
    }
    Ok(Patch { programs, others })
}

/// The patch's tables and its cabinets by volume. `Err(None)` is a file that
/// isn't an InstallShield 6 setup at all.
fn patch_setup(path: &Path) -> Result<(Vec<u8>, Vec<Vec<u8>>), Option<String>> {
    let read = |path: &Path| -> Result<Vec<u8>, Option<String>> {
        let size = std::fs::metadata(path).map_err(|error| Some(format!("{} can't be read: {error}", path.display())))?.len();
        if size > BIGGEST_PART {
            return Err(None);
        }
        std::fs::read(path).map_err(|error| Some(format!("{} can't be read: {error}", path.display())))
    };
    // The unpacked setup: its folder, or its `data1.hdr`.
    let folder = if path.is_dir() { Some(path.to_path_buf()) } else { path.file_name().filter(|name| name.eq_ignore_ascii_case("data1.hdr")).and(path.parent().map(Path::to_path_buf)) };
    if let Some(folder) = folder {
        let mut files = Vec::new();
        list(&folder, "", 1, &mut files);
        let find = |name: &str| files.iter().find(|file| base_name(&file.path).eq_ignore_ascii_case(name)).and_then(|file| file.on_disk.clone());
        let header = read(&find("data1.hdr").ok_or(None)?)?;
        let mut cabinets = Vec::new();
        for volume in 1..=8 {
            cabinets.push(match find(&format!("data{volume}.cab")) {
                Some(cabinet) => read(&cabinet)?,
                None => Vec::new(),
            });
        }
        return Ok((header, cabinets));
    }
    let mut bytes = read(path)?;
    // A zip holding the program, which holds a cabinet (or a zip) of the setup.
    for _ in 0..2 {
        if let Some(found) = mscab::files(&bytes) {
            let files = found.map_err(Some)?;
            let find = |name: &str| files.iter().find(|(file, _)| file.eq_ignore_ascii_case(name)).map(|(_, data)| data.clone());
            if let Some(header) = find("data1.hdr") {
                let cabinets = (1..=8).map(|volume| find(&format!("data{volume}.cab")).unwrap_or_default()).collect();
                return Ok((header, cabinets));
            }
        }
        if !unzip::has_zip(&bytes) {
            return Err(None);
        }
        if let Ok(Some(header)) = unzip::member(&bytes, "data1.hdr", BIGGEST_PART as usize) {
            let mut cabinets = Vec::new();
            for volume in 1..=8 {
                cabinets.push(unzip::member(&bytes, &format!("data{volume}.cab"), BIGGEST_PART as usize).map_err(Some)?.unwrap_or_default());
            }
            return Ok((header, cabinets));
        }
        let names = unzip::names(&bytes).map_err(|_| None)?;
        let inner = names.iter().find(|name| name.to_lowercase().ends_with(".exe") || name.to_lowercase().ends_with(".zip")).ok_or(None)?;
        bytes = unzip::member(&bytes, inner, BIGGEST_PART as usize).map_err(Some)?.ok_or(None)?;
    }
    Err(None)
}

/// The pack a fresh install gets as `fakk/pak1.pk3`: the chosen language if the
/// CD has it, else English, else the CD's first.
pub fn install_language(setup: &Setup, chosen: &str) -> Option<&'static str> {
    let languages = setup.languages();
    languages.iter().copied().find(|code| code.eq_ignore_ascii_case(chosen)).or_else(|| languages.iter().copied().find(|code| *code == "ENU")).or_else(|| languages.first().copied())
}

/// Installs the game from the CD (and the patch, for programs the CD lacks) into
/// `target`, which mustn't exist. `progress` gets the bytes written so far and
/// the total, and returns false to stop.
pub fn install(game: &Game, setup: &Setup, patch: Option<&Patch>, language: &str, target: &Path, progress: &mut dyn FnMut(u64, u64) -> bool) -> Result<(), String> {
    let no_pack = "The CD has no language pack (INSTALL/FAKK/PAK1.PK3, or one in a language folder)";
    let code = install_language(setup, language).ok_or(no_pack)?;
    let pack = setup.packs().into_iter().find(|(known, _)| *known == code).ok_or(no_pack)?.1;
    // Every file, as (where it goes, from the cabinets or the patch, or from the CD).
    let mut made: Vec<(String, Vec<u8>)> = Vec::new();
    for (index, module) in game.modules.iter().enumerate() {
        let data = match (patch, &setup.programs[index]) {
            (Some(patch), _) => patch.programs[index].clone(),
            (None, Some(data)) => data.clone(),
            (None, None) => return Err(format!("The CD's {} isn't 1.02: add the {PATCH_NAME}", base_name(module.file))),
        };
        made.push((module.file.to_string(), data));
    }
    for name in SOUND {
        if let Some(member) = setup::named(&setup.members, name).find(|member| member.is_inside()) {
            if let Some(cabinet) = member.volume.checked_sub(1).and_then(|index| setup.cabinets.get(index as usize)) {
                made.push((format!("snddrivers/{name}"), setup::read(member, cabinet)?));
            }
        }
    }
    let mut copied: Vec<(CdFile, String)> = Vec::new();
    for (from, to, needed) in BESIDE.iter().copied().chain([(pack.as_str(), "fakk/pak1.pk3", true)]) {
        match setup.cd.find(from) {
            Some(file) => copied.push((file.clone(), to.to_string())),
            None if !needed => {}
            None => return Err(format!("The CD has no {from}")),
        }
    }
    // The patch's files go over the CD's.
    for (to, data) in patch.map_or(&[][..], |patch| &patch.others[..]) {
        copied.retain(|(_, place)| place != to);
        made.retain(|(place, _)| place != to);
        made.push((to.to_string(), data.clone()));
    }
    let total = made.iter().map(|(_, data)| data.len() as u64).sum::<u64>() + copied.iter().map(|(file, _)| file.size).sum::<u64>();
    // Appended, not `with_extension`, which would cut a name at its last dot.
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(".installing");
    let partial = target.with_file_name(name);
    let failed = |error: std::io::Error| format!("The game couldn't be installed into {}: {error}", target.display());
    let _ = std::fs::remove_dir_all(&partial);
    let mut written = 0;
    let stopped = || "The install was stopped".to_string();
    for (place, data) in &made {
        let path = partial.join(place);
        std::fs::create_dir_all(path.parent().unwrap_or(&partial)).map_err(failed)?;
        std::fs::write(&path, data).map_err(failed)?;
        written += data.len() as u64;
        if !progress(written, total) {
            let _ = std::fs::remove_dir_all(&partial);
            return Err(stopped());
        }
    }
    let mut buffer = vec![0u8; 1 << 20];
    for (file, place) in &copied {
        let path = partial.join(place);
        std::fs::create_dir_all(path.parent().unwrap_or(&partial)).map_err(failed)?;
        let mut out = std::fs::File::create(&path).map_err(failed)?;
        let mut from = setup.cd.reader(file)?;
        let mut left = file.size;
        while left > 0 {
            let count = from.read(&mut buffer).map_err(|error| format!("{} on the CD can't be read: {error}", file.path))?;
            if count == 0 {
                return Err(format!("{} on the CD ends early", file.path));
            }
            let count = count.min(left as usize);
            out.write_all(&buffer[..count]).map_err(failed)?;
            left -= count as u64;
            written += count as u64;
            if !progress(written, total) {
                drop(out);
                let _ = std::fs::remove_dir_all(&partial);
                return Err(stopped());
            }
        }
    }
    std::fs::rename(&partial, target).map_err(failed)?;
    println!("installed from {} ({code}{}) into {}", setup.cd.place.display(), if patch.is_some() { ", with the patch" } else { "" }, target.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::installshield6::tests::setup_of;

    const EXE: &[u8] = b"the program, 1.02";
    const OLD_EXE: &[u8] = b"the program, protected";
    const DLL: &[u8] = b"the game";

    fn leak(text: String) -> &'static str {
        Box::leak(text.into_boxed_str())
    }

    fn game() -> Game {
        let modules: &'static [Module] = Box::leak(Box::new([
            Module { file: "fakk2.exe", base: 0x400000, sha256: leak(format!("{} {}", sha256(EXE), sha256(b"the program, uk"))), name: "patch 1.02" },
            Module { file: "fakk/gamex86.dll", base: 0x10000000, sha256: leak(sha256(DLL)), name: "" },
        ]));
        Game {
            title: "Test",
            version: "",
            needs: "",
            command: "",
            switches: &[],
            renderers: &[],
            languages: &[],
            mods: &[],
            checks: &[],
            modules,
            table: &[],
            icon: &[],
            music: &[],
            registry: &[],
            cd: "",
            theme: "",
        }
    }

    /// A CD copy in a temporary folder, with its setup holding `exe`.
    fn cd_with(name: &str, exe: &[u8]) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("fakk2-cd-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let install = folder.join("Install");
        std::fs::create_dir_all(install.join("fakk").join("enu")).unwrap();
        std::fs::create_dir_all(install.join("FAKK").join("DEU")).unwrap();
        let (header, cabinet) = setup_of(&[("fakk2.exe", exe, true, true), ("gamex86.dll", DLL, true, true), ("Mss32.dll", b"miles", false, true), ("pak0.pk3", b"", false, false)]);
        std::fs::write(install.join("data1.hdr"), header).unwrap();
        std::fs::write(install.join("DATA1.CAB"), cabinet).unwrap();
        std::fs::write(install.join("fakk").join("pak0.pk3"), b"the levels").unwrap();
        std::fs::write(install.join("fakk").join("default.cfg"), b"defaults").unwrap();
        std::fs::write(install.join("fakk").join("enu").join("pak1.pk3"), b"english").unwrap();
        std::fs::write(install.join("FAKK").join("DEU").join("PAK1.PK3"), b"deutsch").unwrap();
        folder
    }

    fn read(folder: &Path, file: &str) -> Vec<u8> {
        std::fs::read(folder.join(file)).unwrap_or_default()
    }

    #[test]
    fn installs_a_cd_with_the_right_programs() {
        let game = game();
        let cd = cd_with("whole", EXE);
        let setup = read_setup(&game, &cd).unwrap().unwrap();
        assert!(!setup.needs_patch());
        assert_eq!(setup.languages(), ["ENU", "DEU"]);
        let target = cd.join("installed");
        install(&game, &setup, None, "DEU", &target, &mut |_, _| true).unwrap();
        assert_eq!(read(&target, "fakk2.exe"), EXE);
        assert_eq!(read(&target, "fakk/gamex86.dll"), DLL);
        assert_eq!(read(&target, "snddrivers/Mss32.dll"), b"miles");
        assert_eq!(read(&target, "fakk/pak0.pk3"), b"the levels");
        assert_eq!(read(&target, "fakk/pak1.pk3"), b"deutsch");
        assert_eq!(read(&target, "fakk/default.cfg"), b"defaults");
        assert!(!target.join("fakk/autoexec.cfg").exists());
        assert!(!cd.join("installed.installing").exists());
        std::fs::remove_dir_all(&cd).unwrap();
    }

    #[test]
    fn a_cd_with_another_program_needs_the_patch() {
        let game = game();
        let cd = cd_with("old", OLD_EXE);
        let setup = read_setup(&game, &cd).unwrap().unwrap();
        assert!(setup.needs_patch());
        let target = cd.join("installed");
        assert!(install(&game, &setup, None, "", &target, &mut |_, _| true).is_err());
        assert!(!target.exists());

        // The patch as its zip, holding the self-extracting program.
        let (patch_header, patch_cabinet) = setup_of(&[("fakk2.exe", b"the program, uk", true, true), ("gamex86.dll", DLL, true, true), ("pak2.pk3", b"fixes", true, true), ("autoexec.cfg", b"patched", false, true)]);
        let mut program = b"MZ self-extracting code".to_vec();
        program.extend(unzip::tests::zip_of(&[("Disk1/data1.hdr", &patch_header), ("Disk1/data1.cab", &patch_cabinet), ("Disk1/Setup.exe", b"MZ")]));
        let zip = unzip::tests::zip_of(&[("readme.txt", b"read me"), ("HMF2_UK_102.exe", &program)]);
        let file = cd.join("hmf2uk102.zip");
        std::fs::write(&file, zip).unwrap();
        let patch = read_patch(&game, &file).unwrap();
        install(&game, &setup, Some(&patch), "", &target, &mut |_, _| true).unwrap();
        assert_eq!(read(&target, "fakk2.exe"), b"the program, uk");
        assert_eq!(read(&target, "fakk/pak1.pk3"), b"english", "English unless chosen");
        assert_eq!(read(&target, "fakk/pak2.pk3"), b"fixes");
        assert_eq!(read(&target, "fakk/autoexec.cfg"), b"patched");
        std::fs::remove_dir_all(&cd).unwrap();
    }

    #[test]
    fn installs_a_cd_of_one_language() {
        let game = game();
        let cd = cd_with("one", EXE);
        let fakk = cd.join("Install").join("fakk");
        std::fs::remove_dir_all(fakk.join("enu")).unwrap();
        std::fs::remove_dir_all(cd.join("Install").join("FAKK").join("DEU")).ok();
        std::fs::write(fakk.join("pak1.pk3"), b"the only language").unwrap();
        std::fs::write(fakk.join("pak2.pk3"), b"the CD's fixes").unwrap();
        let setup = read_setup(&game, &cd).unwrap().unwrap();
        assert_eq!(setup.languages(), ["OWN"]);
        let target = cd.join("installed");
        // A language chosen for another CD doesn't stop the install.
        install(&game, &setup, None, "DEU", &target, &mut |_, _| true).unwrap();
        assert_eq!(read(&target, "fakk/pak1.pk3"), b"the only language");
        assert_eq!(read(&target, "fakk/pak2.pk3"), b"the CD's fixes");
        std::fs::remove_dir_all(&cd).unwrap();
    }

    #[test]
    fn a_wrong_patch_or_another_cd_is_refused() {
        let game = game();
        let cd = cd_with("wrong", OLD_EXE);
        let (header, cabinet) = setup_of(&[("fakk2.exe", b"the program, 1.01", true, true), ("gamex86.dll", DLL, true, true)]);
        let file = cd.join("other.zip");
        std::fs::write(&file, unzip::tests::zip_of(&[("data1.hdr", &header), ("data1.cab", &cabinet)])).unwrap();
        assert!(read_patch(&game, &file).err().unwrap().contains("different version"));
        std::fs::write(&file, b"not a patch").unwrap();
        assert!(read_patch(&game, &file).is_err());
        // A folder with no setup isn't a CD of this game.
        assert!(read_setup(&game, &cd.join("Install").join("fakk")).is_none());
        // An install stopped half-way leaves nothing.
        let setup = read_setup(&game, &cd_with("stop", EXE)).unwrap().unwrap();
        let target = cd.join("stopped");
        assert!(install(&game, &setup, None, "", &target, &mut |_, _| false).is_err());
        assert!(!target.exists() && !target.with_extension("installing").exists());
        std::fs::remove_dir_all(&cd).unwrap();
        std::fs::remove_dir_all(std::env::temp_dir().join(format!("fakk2-cd-stop-{}", std::process::id()))).unwrap();
    }
}
