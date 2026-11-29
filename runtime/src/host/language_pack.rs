//! FAKK 2's languages. The game has no language setting: its installer copies
//! one language's `pak1.pk3` (menus, texts, speech) from the CD's
//! `INSTALL/FAKK/<CODE>/` into `fakk/`, and the engine loads every pack there.
//! The launcher's "Language disc" row names a CD (a folder, a mounted drive or
//! an image), its "Language" row one of the packs on it, and the game's opens
//! of `fakk/pak1.pk3` are then given that pack. The game folder isn't changed.

use super::disc;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The CD's language folders and the names the launcher shows.
pub const LANGUAGES: [(&str, &str); 5] = [("ENU", "English"), ("DEU", "Deutsch"), ("FRA", "Francais"), ("ESP", "Espanol"), ("ITA", "Italiano")];

/// The file the installer copies, as the game opens it.
const GAME_FILE: &str = "fakk/pak1.pk3";

/// A pack's place on the CD.
fn disc_file(code: &str) -> String {
    format!("INSTALL/FAKK/{code}/PAK1.PK3")
}

/// The pack the game gets in place of its own, once chosen.
static CHOSEN: OnceLock<PathBuf> = OnceLock::new();

/// The pack to open for a game path relative to its folder, if it's the
/// installed language's and another was chosen.
pub fn replacement(relative: &str) -> Option<&'static Path> {
    let relative = relative.replace('\\', "/");
    relative.trim_start_matches("./").eq_ignore_ascii_case(GAME_FILE).then(|| CHOSEN.get().map(PathBuf::as_path)).flatten()
}

/// A path under `folder`, matched without case as on the CD.
fn find_in(folder: &Path, relative: &str) -> Option<PathBuf> {
    let mut path = folder.to_path_buf();
    for part in relative.split('/') {
        let entry = std::fs::read_dir(&path).ok()?.flatten().find(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(part))?;
        path = entry.path();
    }
    path.is_file().then_some(path)
}

/// Where a chosen disc is: a folder (a copy, or a mounted drive), or an image.
fn source(disc_place: &str) -> Option<Result<PathBuf, PathBuf>> {
    if disc_place.is_empty() {
        return None;
    }
    let path = Path::new(disc_place);
    if disc::is_image(path) {
        return Some(Err(path.to_path_buf()));
    }
    if path.is_dir() {
        // A folder holding only an image stands for it.
        if find_in(path, "INSTALL").is_none() {
            if let Some(image) = disc::image_in(path) {
                return Some(Err(image));
            }
        }
        return Some(Ok(path.to_path_buf()));
    }
    None
}

/// The codes of the languages a disc holds, in `LANGUAGES` order.
pub fn available(disc_place: &str) -> Vec<&'static str> {
    match source(disc_place) {
        None => Vec::new(),
        Some(Ok(folder)) => LANGUAGES.iter().map(|(code, _)| *code).filter(|code| find_in(&folder, &disc_file(code)).is_some()).collect(),
        Some(Err(image)) => {
            let Ok(mut opened) = disc::Disc::open(&image) else { return Vec::new() };
            let files = opened.files();
            LANGUAGES.iter().map(|(code, _)| *code).filter(|code| files.iter().any(|entry| entry.path.eq_ignore_ascii_case(&disc_file(code)))).collect()
        }
    }
}

/// The launcher's name of a language code.
pub fn label(code: &str) -> &'static str {
    LANGUAGES.iter().find(|(known, _)| known.eq_ignore_ascii_case(code)).map_or("", |(_, label)| *label)
}

/// Makes the chosen pack the one the game opens. A pack in an image is copied
/// out once into `cache` (the port's files folder), since the game reads it
/// for the whole run. An empty code keeps the installed language.
pub fn choose(disc_place: &str, code: &str, cache: &Path) -> Result<(), String> {
    if code.is_empty() {
        return Ok(());
    }
    let wanted = disc_file(code);
    let pack = match source(disc_place) {
        None => return Err(format!("no language disc at {disc_place}")),
        Some(Ok(folder)) => find_in(&folder, &wanted).ok_or_else(|| format!("{disc_place} has no {wanted}"))?,
        Some(Err(image)) => {
            let mut opened = disc::Disc::open(&image)?;
            let entry = opened.files().into_iter().find(|entry| entry.path.eq_ignore_ascii_case(&wanted)).ok_or_else(|| format!("{} has no {wanted}", image.display()))?;
            let copy = cache.join("language-packs").join(code.to_uppercase()).join("pak1.pk3");
            let current = std::fs::metadata(&copy).is_ok_and(|meta| meta.len() == entry.size);
            if !current {
                let data = opened.read(&entry).map_err(|error| format!("{wanted} can't be read: {error}"))?;
                std::fs::create_dir_all(copy.parent().unwrap()).map_err(|error| error.to_string())?;
                std::fs::write(&copy, data).map_err(|error| format!("{} can't be written: {error}", copy.display()))?;
            }
            copy
        }
    };
    println!("language: {} from {}", label(code), pack.display());
    let _ = CHOSEN.set(pack);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_installed_pack_is_replaced() {
        // Nothing is chosen in the tests, so nothing is replaced at all.
        assert!(replacement("fakk/pak0.pk3").is_none());
        assert!(replacement("FAKK\\PAK1.PK3").is_none());
    }

    #[test]
    fn a_disc_copy_lists_its_languages() {
        let folder = std::env::temp_dir().join(format!("fakk2-languages-{}", std::process::id()));
        for code in ["enu", "FRA"] {
            let pack = folder.join("Install").join("fakk").join(code);
            std::fs::create_dir_all(&pack).unwrap();
            std::fs::write(pack.join("pak1.pk3"), b"PK").unwrap();
        }
        let place = folder.display().to_string();
        assert_eq!(available(&place), vec!["ENU", "FRA"]);
        assert!(choose(&place, "DEU", &folder).is_err());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn no_disc_no_languages() {
        assert!(available("").is_empty());
        assert!(choose("", "", Path::new(".")).is_ok());
    }
}
