//! FAKK 2's languages. The game has no language setting: its installer copies
//! one language's `pak1.pk3` (menus, texts, speech) from the CD's
//! `INSTALL/FAKK/<CODE>/` into `fakk/`, and the engine loads every pack there.
//! The launcher's "Language disc" row names a CD (a folder, a mounted drive or
//! an image), its "Language" row one of the packs on it, and the game's opens
//! of `fakk/pak1.pk3` are then given that pack. The game folder isn't changed.
//!
//! A CD made for one language (the US, Argentine and Russian ones) has that pack
//! as `INSTALL/FAKK/PAK1.PK3`, with no language folder; its size says which it is.

use super::disc;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The language codes and the names the launcher shows: the CD's language
/// folders, then `RUS` and `OWN` for CDs of one language, which have no folders.
pub const LANGUAGES: [(&str, &str); 7] = [("ENU", "English"), ("DEU", "Deutsch"), ("FRA", "Francais"), ("ESP", "Espanol"), ("ITA", "Italiano"), ("RUS", "Russian"), (OWN, "CD's own")];

/// A one-language CD's pack of a size not known.
const OWN: &str = "OWN";

/// The pack of a CD of one language.
const LOOSE: &str = "INSTALL/FAKK/PAK1.PK3";

/// The packs seen on such CDs, by size: the US and Argentine CDs' (the Europe
/// CD's English one) and the Russian CD's (Buka).
const LOOSE_SIZES: [(u64, &str); 2] = [(37_092_091, "ENU"), (36_347_145, "RUS")];

/// The file the installer copies, as the game opens it.
const GAME_FILE: &str = "fakk/pak1.pk3";

/// The packs on a CD, as (code, place on the CD) in `LANGUAGES` order.
/// `size_of` gives the size of the file at a place, if it's there.
pub fn packs(size_of: impl Fn(&str) -> Option<u64>) -> Vec<(&'static str, String)> {
    let in_folders: Vec<_> = LANGUAGES.iter().map(|(code, _)| (*code, format!("INSTALL/FAKK/{code}/PAK1.PK3"))).filter(|(_, place)| size_of(place).is_some()).collect();
    if !in_folders.is_empty() {
        return in_folders;
    }
    let Some(size) = size_of(LOOSE) else { return Vec::new() };
    let code = LOOSE_SIZES.iter().find(|(known, _)| *known == size).map_or(OWN, |(_, code)| code);
    vec![(code, LOOSE.to_string())]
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

/// `packs` of a disc copied or mounted as `folder`.
fn folder_packs(folder: &Path) -> Vec<(&'static str, String)> {
    packs(|place| find_in(folder, place).and_then(|path| std::fs::metadata(path).ok()).map(|meta| meta.len()))
}

/// `packs` of a disc image holding these files.
fn image_packs(files: &[disc::Entry]) -> Vec<(&'static str, String)> {
    packs(|place| files.iter().find(|entry| entry.path.eq_ignore_ascii_case(place)).map(|entry| entry.size))
}

/// The codes of the languages a disc holds, in `LANGUAGES` order.
pub fn available(disc_place: &str) -> Vec<&'static str> {
    let found = match source(disc_place) {
        None => Vec::new(),
        Some(Ok(folder)) => folder_packs(&folder),
        Some(Err(image)) => disc::Disc::open(&image).map_or(Vec::new(), |mut opened| image_packs(&opened.files())),
    };
    found.into_iter().map(|(code, _)| code).collect()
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
    let missing = |place: &str| format!("{place} has no {} language pack", code.to_uppercase());
    let place_of = |found: Vec<(&'static str, String)>| found.into_iter().find(|(known, _)| known.eq_ignore_ascii_case(code)).map(|(_, place)| place);
    let pack = match source(disc_place) {
        None => return Err(format!("no language disc at {disc_place}")),
        Some(Ok(folder)) => place_of(folder_packs(&folder)).and_then(|place| find_in(&folder, &place)).ok_or_else(|| missing(disc_place))?,
        Some(Err(image)) => {
            let mut opened = disc::Disc::open(&image)?;
            let files = opened.files();
            let wanted = place_of(image_packs(&files)).ok_or_else(|| missing(&image.display().to_string()))?;
            let entry = files.into_iter().find(|entry| entry.path.eq_ignore_ascii_case(&wanted)).ok_or_else(|| missing(&image.display().to_string()))?;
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
    fn a_cd_of_one_language_has_its_pack_without_a_folder() {
        let sized = |files: &'static [(&str, u64)]| packs(move |place| files.iter().find(|(known, _)| known.eq_ignore_ascii_case(place)).map(|(_, size)| *size));
        let loose = |code: &'static str| vec![(code, LOOSE.to_string())];
        assert_eq!(sized(&[("Install/fakk/pak1.pk3", 37_092_091)]), loose("ENU"));
        assert_eq!(sized(&[("INSTALL/FAKK/PAK1.PK3", 36_347_145)]), loose("RUS"));
        assert_eq!(sized(&[("INSTALL/FAKK/PAK1.PK3", 5)]), loose("OWN"));
        // Language folders say it themselves.
        assert_eq!(sized(&[("INSTALL/FAKK/PAK1.PK3", 5), ("INSTALL/FAKK/ITA/PAK1.PK3", 5)]), vec![("ITA", "INSTALL/FAKK/ITA/PAK1.PK3".to_string())]);
        assert!(sized(&[("INSTALL/FAKK/PAK0.PK3", 5)]).is_empty());

        let folder = std::env::temp_dir().join(format!("fakk2-one-language-{}", std::process::id()));
        let fakk = folder.join("Install").join("Fakk");
        std::fs::create_dir_all(&fakk).unwrap();
        std::fs::write(fakk.join("Pak1.pk3"), b"PK").unwrap();
        assert_eq!(available(&folder.display().to_string()), vec!["OWN"]);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn no_disc_no_languages() {
        assert!(available("").is_empty());
        assert!(choose("", "", Path::new(".")).is_ok());
    }
}
