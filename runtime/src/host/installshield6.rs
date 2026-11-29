//! Reads InstallShield 6 setups, as FAKK 2's CDs and its UK patch 1.02 have
//! them: the tables in `data1.hdr`, the files in `data1.cab`, `data2.cab`...
//! (one per volume). The layout is the one unshield documents
//! (https://github.com/twogood/unshield, "version 6"); the code is the port's own.
//!
//! A setup is untrusted: every place and size is checked, sizes are limited, and
//! only names without folders are kept (they're only compared, never used as
//! paths). Nothing is written here.

use crate::host::unzip;

const SIGNATURE: u32 = 0x2863_5349; // "ISc("
/// The versions seen: the Europe and German CDs and the UK patch all have 0x0100600c.
const MAJOR: u32 = 6;
const ENTRY: usize = 0x57;
const MOST_ENTRIES: usize = 0x1_0000;
/// FAKK 2's biggest file inside a cabinet has 1.7 MB (`gamex86.dll`).
pub(crate) const BIGGEST_FILE: u64 = 64 << 20;
const LONGEST_NAME: usize = 260;

const SPLIT: u16 = 1;
const OBFUSCATED: u16 = 2;
const COMPRESSED: u16 = 4;
const INVALID: u16 = 8;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Member {
    /// Its name, without a folder.
    pub name: String,
    pub size: u64,
    /// The cabinet it's in: 1 for `data1.cab`.
    pub volume: u16,
    packed: u64,
    at: u64,
    flags: u16,
}

impl Member {
    /// Whether its data is in a cabinet. The setup lists files it copies from
    /// beside the cabinets too (FAKK 2's `pak0.pk3`), with no data.
    pub fn is_inside(&self) -> bool {
        self.at != 0
    }
}

fn u16_at(bytes: &[u8], at: usize) -> Result<u16, String> {
    let field = at.checked_add(2).and_then(|end| bytes.get(at..end)).ok_or("the setup's tables are cut short")?;
    Ok(u16::from_le_bytes(field.try_into().unwrap()))
}

fn u32_at(bytes: &[u8], at: usize) -> Result<u32, String> {
    let field = at.checked_add(4).and_then(|end| bytes.get(at..end)).ok_or("the setup's tables are cut short")?;
    Ok(u32::from_le_bytes(field.try_into().unwrap()))
}

fn u64_at(bytes: &[u8], at: usize) -> Result<u64, String> {
    let field = at.checked_add(8).and_then(|end| bytes.get(at..end)).ok_or("the setup's tables are cut short")?;
    Ok(u64::from_le_bytes(field.try_into().unwrap()))
}

fn name_at(bytes: &[u8], at: usize) -> Result<String, String> {
    let rest = bytes.get(at..).ok_or("a name is outside the setup's tables")?;
    let length = rest.iter().take(LONGEST_NAME).position(|&byte| byte == 0).ok_or("a name in the setup has no end")?;
    Ok(rest[..length].iter().map(|&byte| byte as char).collect())
}

/// Whether `bytes` start like a setup's tables (`data1.hdr`) of a version this reads.
pub(crate) fn is_header(bytes: &[u8]) -> bool {
    u32_at(bytes, 0) == Ok(SIGNATURE) && u32_at(bytes, 4).is_ok_and(|version| (version >> 12) & 0xf == MAJOR)
}

/// The files a setup's tables (`data1.hdr`) list.
pub(crate) fn members(header: &[u8]) -> Result<Vec<Member>, String> {
    if u32_at(header, 0)? != SIGNATURE {
        return Err("not an InstallShield setup".into());
    }
    let version = u32_at(header, 4)?;
    if (version >> 12) & 0xf != MAJOR {
        return Err(format!("InstallShield version {version:#x} isn't known"));
    }
    let descriptor = u32_at(header, 12)? as usize;
    let table = descriptor.checked_add(u32_at(header, descriptor + 0x0c)? as usize).ok_or("the setup's tables are damaged")?;
    let folders = u32_at(header, descriptor + 0x1c)? as usize;
    let files = u32_at(header, descriptor + 0x28)? as usize;
    let entries = table.checked_add(u32_at(header, descriptor + 0x2c)? as usize).ok_or("the setup's tables are damaged")?;
    if folders > MOST_ENTRIES || files > MOST_ENTRIES {
        return Err("the setup's tables are too big".into());
    }
    let mut members = Vec::new();
    for number in 0..files {
        let entry = entries + number * ENTRY;
        let bytes = header.get(entry..entry + ENTRY).ok_or("a file entry is outside the setup's tables")?;
        let flags = u16_at(bytes, 0)?;
        let name = u32_at(bytes, 0x3a)? as usize;
        // Deleted entries keep their places, with garbage for names.
        if flags & INVALID != 0 || name == 0 {
            continue;
        }
        if u16_at(bytes, 0x3e)? as usize >= folders {
            return Err("a file entry's folder isn't there".into());
        }
        let name = name_at(header, table.checked_add(name).ok_or("a name is outside the setup's tables")?)?;
        // Names are only compared, but one with a folder or a drive in it isn't a plain file's.
        if name.is_empty() || name.contains(['/', '\\', ':']) || name == ".." {
            return Err(format!("the setup has a name that isn't safe: {name:?}"));
        }
        members.push(Member {
            name,
            size: u64_at(bytes, 0x02)?,
            packed: u64_at(bytes, 0x0a)?,
            at: u64_at(bytes, 0x12)?,
            volume: u16_at(bytes, 0x55)?,
            flags,
        });
    }
    Ok(members)
}

/// The members named `name`, in any case: a setup can hold several, one per
/// language (`license.txt`), or one file twice.
pub(crate) fn named<'a>(members: &'a [Member], name: &str) -> impl Iterator<Item = &'a Member> + 'a {
    let name = name.to_string();
    members.iter().filter(move |member| member.name.eq_ignore_ascii_case(&name))
}

/// One file, unpacked from the bytes of the cabinet its `volume` names.
pub(crate) fn read(member: &Member, cabinet: &[u8]) -> Result<Vec<u8>, String> {
    let broken = |what: &str| format!("{} in the setup {what}", member.name);
    if member.flags & (SPLIT | OBFUSCATED) != 0 {
        return Err(broken("is split or obfuscated"));
    }
    if member.size > BIGGEST_FILE {
        return Err(broken("is too big"));
    }
    if !member.is_inside() {
        return Err(broken("isn't inside a cabinet"));
    }
    let compressed = member.flags & COMPRESSED != 0;
    let length = if compressed { member.packed } else { member.size };
    let data = member.at.checked_add(length).and_then(|end| cabinet.get(member.at as usize..end as usize)).ok_or_else(|| broken("is outside its cabinet: it's cut short or damaged"))?;
    let mut out = Vec::with_capacity(member.size as usize);
    if compressed {
        // Chunks: a 16-bit length, then a raw deflate stream of its own.
        let mut at = 0;
        while at < data.len() {
            let chunk = u16_at(data, at).map_err(|_| broken("has half a chunk"))? as usize;
            at += 2;
            let part = data.get(at..at + chunk).ok_or_else(|| broken("has a chunk past its end"))?;
            at += chunk;
            let room = member.size as usize - out.len();
            unzip::inflate_into(part, room, &mut out).map_err(|problem| broken(&format!("is damaged: {problem}")))?;
        }
    } else {
        out.extend_from_slice(data);
    }
    if out.len() as u64 != member.size {
        return Err(broken("has the wrong size"));
    }
    Ok(out)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A made-up file: its name, contents, whether it's compressed, and whether
    /// its data is inside the cabinet (else it's listed with none, as `pak0.pk3`).
    pub(crate) type Made<'a> = (&'a str, &'a [u8], bool, bool);

    const DESCRIPTOR: usize = 0x200;
    const TABLE: usize = 0x240;
    /// Where the data starts in the made cabinet, as in real ones.
    const DATA: usize = 0x200;

    /// A setup made here, as (`data1.hdr`, `data1.cab`): deflated files are in
    /// chunks of stored deflate blocks, all in volume 1.
    pub(crate) fn setup_of(files: &[Made]) -> (Vec<u8>, Vec<u8>) {
        // The folder table: one folder, named "".
        let mut table = vec![0u8; 4];
        table[..4].copy_from_slice(&4u32.to_le_bytes());
        table.push(0);
        let mut names = Vec::new();
        for (name, ..) in files {
            names.push(table.len() as u32);
            table.extend(name.as_bytes());
            table.push(0);
        }
        let entries = table.len();
        let mut cabinet = vec![0u8; DATA];
        for (index, (_, contents, compressed, inside)) in files.iter().enumerate() {
            let at = if *inside { cabinet.len() as u64 } else { 0 };
            let before = cabinet.len();
            if *inside {
                if *compressed {
                    for part in contents.chunks(4) {
                        let length = part.len() as u16;
                        cabinet.extend((length + 5).to_le_bytes());
                        cabinet.push(1);
                        cabinet.extend(length.to_le_bytes());
                        cabinet.extend((!length).to_le_bytes());
                        cabinet.extend(part);
                    }
                } else {
                    cabinet.extend(*contents);
                }
            }
            let mut entry = vec![0u8; ENTRY];
            let flags = if *compressed { COMPRESSED } else { 0 };
            entry[0..2].copy_from_slice(&flags.to_le_bytes());
            entry[0x02..0x0a].copy_from_slice(&(contents.len() as u64).to_le_bytes());
            entry[0x0a..0x12].copy_from_slice(&((cabinet.len() - before) as u64).to_le_bytes());
            entry[0x12..0x1a].copy_from_slice(&at.to_le_bytes());
            entry[0x3a..0x3e].copy_from_slice(&names[index].to_le_bytes());
            entry[0x55..0x57].copy_from_slice(&1u16.to_le_bytes());
            table.extend(entry);
        }
        let mut header = vec![0u8; TABLE];
        let mut put = |at: usize, value: u32| header[at..at + 4].copy_from_slice(&value.to_le_bytes());
        put(0, SIGNATURE);
        put(4, 0x0100_600c);
        put(12, DESCRIPTOR as u32);
        put(DESCRIPTOR + 0x0c, (TABLE - DESCRIPTOR) as u32);
        put(DESCRIPTOR + 0x1c, 1);
        put(DESCRIPTOR + 0x28, files.len() as u32);
        put(DESCRIPTOR + 0x2c, entries as u32);
        header.extend(table);
        (header, cabinet)
    }

    fn read_first(header: &[u8], cabinet: &[u8]) -> Result<Vec<u8>, String> {
        let members = members(header)?;
        read(members.first().ok_or("no member")?, cabinet)
    }

    /// Where the first file's entry is in a setup from `setup_of`.
    fn first_entry(header: &[u8]) -> usize {
        TABLE + u32_at(header, DESCRIPTOR + 0x2c).unwrap() as usize
    }

    #[test]
    fn reads_stored_and_deflated_files() {
        let (header, cabinet) = setup_of(&[("Stored.cfg", b"as it is", false, true), ("gamex86.dll", b"in several chunks", true, true), ("pak0.pk3", b"beside", false, false)]);
        assert!(is_header(&header));
        let members = members(&header).unwrap();
        let names: Vec<&str> = members.iter().map(|member| member.name.as_str()).collect();
        assert_eq!(names, ["Stored.cfg", "gamex86.dll", "pak0.pk3"]);
        let packed = named(&members, "GAMEX86.DLL").next().unwrap();
        assert_eq!(read(packed, &cabinet).unwrap(), b"in several chunks");
        assert_eq!(read(&members[0], &cabinet).unwrap(), b"as it is");
        assert_eq!(packed.volume, 1);
        assert!(!members[2].is_inside());
        assert!(read(&members[2], &cabinet).is_err(), "no data in the cabinet");
    }

    #[test]
    fn a_cut_setup_is_an_error() {
        for compressed in [false, true] {
            let (header, cabinet) = setup_of(&[("File.bin", b"some contents", compressed, true)]);
            assert!(read_first(&header, &cabinet).is_ok());
            for end in 0..header.len() {
                assert!(read_first(&header[..end], &cabinet).is_err(), "tables cut at {end}");
            }
            for end in 0..cabinet.len() {
                assert!(read_first(&header, &cabinet[..end]).is_err(), "cabinet cut at {end}");
            }
        }
    }

    #[test]
    fn a_damaged_setup_never_panics() {
        let (header, cabinet) = setup_of(&[("File.bin", b"some contents", true, true)]);
        for at in 0..header.len() {
            for value in [0, 0x7f, 0xff] {
                let mut changed = header.clone();
                changed[at] = value;
                let _ = read_first(&changed, &cabinet);
            }
        }
        for at in DATA..cabinet.len() {
            for value in [0, 0x7f, 0xff] {
                let mut changed = cabinet.clone();
                changed[at] = value;
                let _ = read_first(&header, &changed);
            }
        }
        // A chunk's stream whose block check is wrong.
        let mut changed = cabinet.clone();
        changed[DATA + 5] ^= 0xff;
        assert!(read_first(&header, &changed).is_err());
    }

    #[test]
    fn places_out_of_range_are_errors() {
        let (header, cabinet) = setup_of(&[("File.bin", b"some contents", true, true)]);
        let entry = first_entry(&header);
        // The sizes, the data's place, the name, the folder, and the tables' places.
        for (at, wide) in [(entry + 0x02, true), (entry + 0x0a, true), (entry + 0x12, true), (entry + 0x3a, false), (entry + 0x3e, false), (12, false), (DESCRIPTOR + 0x0c, false), (DESCRIPTOR + 0x2c, false), (DESCRIPTOR + 0x1c, false), (DESCRIPTOR + 0x28, false)] {
            let mut changed = header.clone();
            if wide {
                changed[at..at + 8].copy_from_slice(&0xffff_ffff_ffff_fff0u64.to_le_bytes());
            } else {
                changed[at..at + 2].copy_from_slice(&[0xf0, 0xff]);
                if at != entry + 0x3e {
                    changed[at + 2..at + 4].copy_from_slice(&[0xff, 0xff]);
                }
            }
            assert!(read_first(&changed, &cabinet).is_err(), "field at {at:#x}");
        }
    }

    #[test]
    fn other_formats_and_kinds_are_refused() {
        let (header, cabinet) = setup_of(&[("File.bin", b"data", false, true)]);
        let mut changed = header.clone();
        changed[0] = b'X';
        assert!(!is_header(&changed));
        assert!(members(&changed).is_err());
        // InstallShield 5 (Drakan's), whose tables are elsewhere.
        let mut changed = header.clone();
        changed[4..8].copy_from_slice(&0x0100_0004u32.to_le_bytes());
        assert!(!is_header(&changed));
        assert!(members(&changed).is_err());
        let entry = first_entry(&header);
        for flag in [SPLIT, OBFUSCATED] {
            let mut changed = header.clone();
            changed[entry] = flag as u8;
            assert!(read_first(&changed, &cabinet).is_err(), "flag {flag}");
        }
        // A deleted entry is left out, whatever its name says.
        let (mut changed, _) = setup_of(&[("..", b"data", false, true)]);
        let entry = first_entry(&changed);
        changed[entry] = INVALID as u8;
        assert!(members(&changed).unwrap().is_empty());
    }

    #[test]
    fn names_with_folders_are_refused() {
        for name in ["..", "a/b", "a\\b", "C:x", ""] {
            let (header, _) = setup_of(&[(name, b"data", false, true)]);
            assert!(members(&header).is_err(), "{name:?}");
        }
    }
}
