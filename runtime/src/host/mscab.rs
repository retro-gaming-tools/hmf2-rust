//! Reads a Microsoft cabinet (`MSCF`) inside another file, as InstallShield's
//! PackageForTheWeb puts one in a self-extracting program: FAKK 2's UK patch
//! `HMF2_UK_102.exe` holds its `Disk1/` setup that way. Only what such a cabinet
//! uses: uncompressed or MSZIP folders, one cabinet (no sets). The layout is the
//! one Microsoft's cabinet format documents; the code is the port's own.
//!
//! The cabinet is untrusted: every place and size is checked, the output is
//! limited, and names are only compared, never used as paths.

use super::unzip;

const SIGNATURE: &[u8; 4] = b"MSCF";
/// What the files of one cabinet may add up to: the patch's are 3 MB.
const MOST_OUTPUT: usize = 64 << 20;
const MOST_FILES: usize = 4096;
const MOST_FOLDERS: usize = 64;
const RESERVE_PRESENT: u16 = 4;
const PREVIOUS_CABINET: u16 = 1;
const NEXT_CABINET: u16 = 2;
/// The block size of MSZIP, and the most any block unpacks to.
const BLOCK: usize = 32 * 1024;

fn u16_at(bytes: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_le_bytes(bytes.get(at..at.checked_add(2)?)?.try_into().ok()?) as usize)
}

fn u32_at(bytes: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(bytes.get(at..at.checked_add(4)?)?.try_into().ok()?) as usize)
}

/// The files of the first cabinet in `bytes` that reads, as (name without its
/// folder, contents). `None` when there's none.
pub(crate) fn files(bytes: &[u8]) -> Option<Result<Vec<(String, Vec<u8>)>, String>> {
    let mut at = 0;
    let mut first_problem = None;
    while let Some(found) = bytes.get(at..)?.windows(4).position(|window| window == SIGNATURE) {
        let start = at + found;
        // Version 1.3, and a size that fits, or it's only those four letters in the code.
        if bytes.get(start + 24..start + 26) == Some(&[3, 1]) && u32_at(bytes, start + 8).is_some_and(|size| start + size <= bytes.len()) {
            match read(&bytes[start..start + u32_at(bytes, start + 8)?]) {
                Ok(files) => return Some(Ok(files)),
                Err(problem) => {
                    first_problem.get_or_insert(problem);
                }
            }
        }
        at = start + 4;
    }
    first_problem.map(Err)
}

fn read(cabinet: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let broken = || "the cabinet is cut short or damaged".to_string();
    let field16 = |at: usize| u16_at(cabinet, at).ok_or_else(broken);
    let field32 = |at: usize| u32_at(cabinet, at).ok_or_else(broken);
    let (files_at, folder_count, file_count, flags) = (field32(16)?, field16(26)?, field16(28)?, field16(30)? as u16);
    if flags & (PREVIOUS_CABINET | NEXT_CABINET) != 0 {
        return Err("the cabinet is one of a set".into());
    }
    if folder_count > MOST_FOLDERS || file_count > MOST_FILES {
        return Err("the cabinet lists too much".into());
    }
    let (mut place, mut folder_reserve, mut data_reserve) = (36, 0, 0);
    if flags & RESERVE_PRESENT != 0 {
        let header_reserve = field16(36)?;
        folder_reserve = *cabinet.get(38).ok_or_else(broken)? as usize;
        data_reserve = *cabinet.get(39).ok_or_else(broken)? as usize;
        place = 40 + header_reserve;
    }
    // Each folder's data, unpacked.
    let mut folders = Vec::new();
    let mut total = 0;
    for _ in 0..folder_count {
        let (mut block, blocks, kind) = (field32(place)?, field16(place + 4)?, field16(place + 6)? & 0x0f);
        place += 8 + folder_reserve;
        let mut out = Vec::new();
        for _ in 0..blocks {
            let (packed, size) = (field16(block + 4)?, field16(block + 6)?);
            let from = block + 8 + data_reserve;
            let data = cabinet.get(from..from.checked_add(packed).ok_or_else(broken)?).ok_or_else(broken)?;
            block = from + packed;
            if size > BLOCK || total + out.len() + size > MOST_OUTPUT {
                return Err("the cabinet unpacks to too much".into());
            }
            let before = out.len();
            match kind {
                0 if packed == size => out.extend_from_slice(data),
                1 => {
                    let stream = data.strip_prefix(b"CK").ok_or("an MSZIP block has no CK")?;
                    unzip::inflate_after(stream, size, &mut out, BLOCK).map_err(|problem| format!("the cabinet is damaged: {problem}"))?;
                }
                0 => return Err(broken()),
                _ => return Err("the cabinet is packed in a way this can't read (only MSZIP)".into()),
            }
            if out.len() - before != size {
                return Err(broken());
            }
        }
        total += out.len();
        folders.push(out);
    }
    let mut place = files_at;
    let mut found = Vec::new();
    for _ in 0..file_count {
        let (size, offset, folder) = (field32(place)?, field32(place + 4)?, field16(place + 8)?);
        let name_from = place + 16;
        let length = cabinet.get(name_from..).ok_or_else(broken)?.iter().take(256).position(|&byte| byte == 0).ok_or_else(broken)?;
        let name = &cabinet[name_from..name_from + length];
        place = name_from + length + 1;
        let data = folders.get(folder).and_then(|data| data.get(offset..offset.checked_add(size)?)).ok_or_else(broken)?;
        let base = name.rsplit(|&byte| byte == b'\\' || byte == b'/').next().unwrap_or(name);
        found.push((base.iter().map(|&byte| byte as char).collect(), data.to_vec()));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cabinet of one MSZIP folder, made here: each block is a stored deflate block.
    fn cabinet_of(files: &[(&str, &[u8])], blocks_of: usize) -> Vec<u8> {
        let all: Vec<u8> = files.iter().flat_map(|(_, data)| data.iter().copied()).collect();
        let mut entries = Vec::new();
        let mut offset = 0u32;
        for (name, data) in files {
            entries.extend((data.len() as u32).to_le_bytes());
            entries.extend(offset.to_le_bytes());
            entries.extend([0u8; 8]); // Folder 0, date, time, attributes.
            entries.extend(format!("\\Disk1\\{name}").as_bytes());
            entries.push(0);
            offset += data.len() as u32;
        }
        let blocks: Vec<&[u8]> = all.chunks(blocks_of).collect();
        let files_at = 36 + 8;
        let data_at = files_at + entries.len();
        let mut cabinet = Vec::new();
        cabinet.extend(SIGNATURE);
        cabinet.extend([0u8; 4]);
        cabinet.extend([0u8; 4]); // The size, set below.
        cabinet.extend([0u8; 4]);
        cabinet.extend((files_at as u32).to_le_bytes());
        cabinet.extend([0u8; 4]);
        cabinet.extend([3, 1]);
        cabinet.extend(1u16.to_le_bytes());
        cabinet.extend((files.len() as u16).to_le_bytes());
        cabinet.extend([0u8; 6]); // Flags, set id, number.
        cabinet.extend((data_at as u32).to_le_bytes());
        cabinet.extend((blocks.len() as u16).to_le_bytes());
        cabinet.extend(1u16.to_le_bytes());
        cabinet.extend(entries);
        for block in blocks {
            let length = block.len() as u16;
            let mut stream = b"CK".to_vec();
            stream.push(1);
            stream.extend(length.to_le_bytes());
            stream.extend((!length).to_le_bytes());
            stream.extend(block);
            cabinet.extend([0u8; 4]);
            cabinet.extend((stream.len() as u16).to_le_bytes());
            cabinet.extend(length.to_le_bytes());
            cabinet.extend(stream);
        }
        let size = (cabinet.len() as u32).to_le_bytes();
        cabinet[8..12].copy_from_slice(&size);
        cabinet
    }

    #[test]
    fn finds_and_reads_a_cabinet_inside_a_program() {
        let mut program = b"MZ code that mentions MSCF once".to_vec();
        program.extend(cabinet_of(&[("data1.hdr", b"tables"), ("data2.cab", b"the game's files")], 5));
        program.extend(b"more of the program");
        let files = files(&program).unwrap().unwrap();
        assert_eq!(files, [("data1.hdr".to_string(), b"tables".to_vec()), ("data2.cab".to_string(), b"the game's files".to_vec())]);
        assert!(super::files(b"no cabinet in here").is_none());
    }

    #[test]
    fn an_mszip_block_reaches_into_the_one_before() {
        // "abcabc" as a literal block, then a block that copies 6 bytes from 6 back,
        // fixed codes: length 6 is symbol 260 (7 bits), distance 6 is code 4 + 1 extra bit.
        let mut out = b"abcabc".to_vec();
        // Fixed block, last: 1, 01; symbol 260 = 0000100; distance code 4 = 00100, extra 1; end 0000000.
        let mut bits: Vec<u8> = vec![1, 1, 0];
        bits.extend([0, 0, 0, 0, 1, 0, 0]);
        bits.extend([0, 0, 1, 0, 0]);
        bits.push(1);
        bits.extend([0; 7]);
        let mut bytes = vec![0u8; bits.len().div_ceil(8)];
        // Huffman codes go most significant bit first, the rest least first: the
        // header bits and extra bit are already in reading order here.
        for (index, bit) in bits.iter().enumerate() {
            bytes[index / 8] |= bit << (index % 8);
        }
        assert!(unzip::inflate_into(&bytes, 6, &mut out.clone()).is_err(), "no history: too far");
        unzip::inflate_after(&bytes, 6, &mut out, BLOCK).unwrap();
        assert_eq!(out, b"abcabcabcabc");
    }

    #[test]
    fn a_damaged_cabinet_never_panics() {
        let cabinet = cabinet_of(&[("data1.hdr", b"tables and more tables")], 7);
        assert!(files(&cabinet).unwrap().is_ok());
        for end in 0..cabinet.len() {
            let _ = files(&cabinet[..end]);
        }
        for at in 0..cabinet.len() {
            for value in [0, 0x7f, 0xff] {
                let mut changed = cabinet.clone();
                changed[at] = value;
                let _ = files(&changed);
            }
        }
        // A set of cabinets, and LZX, are refused.
        let mut changed = cabinet.clone();
        changed[30] = NEXT_CABINET as u8;
        assert!(files(&changed).unwrap().is_err());
        let mut changed = cabinet;
        changed[36 + 6] = 3;
        assert!(files(&changed).unwrap().is_err());
    }
}
