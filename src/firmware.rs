//! Read the board identity from SMBIOS, and stored values from efivarfs and the NVRAM area of the
//! BIOS flash chip. Nothing here writes.

use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::ErrorKind;
use std::os::unix::fs::FileExt;

const EFIVARS: &str = "/sys/firmware/efi/efivars";
const GLOBAL: &str = "8be4df61-93ca-11d2-aa0d-00e098032b8c";

pub struct Identity {
    pub vendor: String,
    pub board: String,
    pub bios: String,
}

pub fn identity() -> Identity {
    let read = |name: &str| {
        fs::read_to_string(format!("/sys/class/dmi/id/{name}"))
            .map(|s| s.trim().to_owned())
            .unwrap_or_default()
    };
    Identity {
        vendor: read("board_vendor"),
        board: read("board_name"),
        bios: read("bios_version"),
    }
}

pub fn uefi() -> bool {
    fs::metadata(EFIVARS).is_ok()
}

/// The data of a UEFI variable, without its 4-byte attribute header.
pub fn variable(name: &str, guid: &str) -> Option<Vec<u8>> {
    let bytes = fs::read(format!("{EFIVARS}/{name}-{guid}")).ok()?;
    bytes.get(4..).map(<[u8]>::to_vec)
}

/// All UEFI variables with one of the given names, as (name, GUID, data).
pub fn variables_named(names: &[&str]) -> Vec<(String, String, Vec<u8>)> {
    let mut found: Vec<_> = fs::read_dir(EFIVARS)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let file = entry.ok()?.file_name().into_string().ok()?;
            let (name, guid) = file.split_at(file.len().checked_sub(37)?);
            let guid = guid.strip_prefix('-')?;
            if !names.contains(&name) {
                return None;
            }
            Some((name.to_owned(), guid.to_owned(), variable(name, guid)?))
        })
        .collect();
    found.sort();
    found
}

/// Boot identifiers and descriptions in firmware order.
pub fn boot_order() -> Vec<(String, Option<String>)> {
    let order = variable("BootOrder", GLOBAL).unwrap_or_default();
    order
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&n| u16::from_le_bytes(n))
        .map(|n| {
            let key = format!("Boot{n:04X}");
            let label = variable(&key, GLOBAL).and_then(|data| description(&data));
            (key, label)
        })
        .collect()
}

/// EFI_LOAD_OPTION: attributes (4 bytes), path length (2 bytes), then a UCS-2 description.
fn description(data: &[u8]) -> Option<String> {
    data.get(6..).map(text)
}

/// Decode UCS-2 text that ends at the first zero character.
pub fn text(data: &[u8]) -> String {
    let units: Vec<u16> = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&c| u16::from_le_bytes(c))
        .take_while(|&u| u != 0)
        .collect();
    String::from_utf16_lossy(&units)
}

const MTD: &str = "/sys/class/mtd";
/// EFI_FIRMWARE_FILE_SYSTEM2_GUID of a firmware volume, 8c8ce578-8a3d-4f1c-9935-896185c32dd3.
const VOLUME: [u8; 16] = *b"\x78\xe5\x8c\x8c\x3d\x8a\x1c\x4f\x99\x35\x89\x61\x85\xc3\x2d\xd3";
/// Name of the file that holds the NVAR records, cef5b9a3-476d-497f-9fdc-e98143e0422c.
const NVAR_FILE: [u8; 16] = *b"\xa3\xb9\xf5\xce\x6d\x47\x7f\x49\x9f\xdc\xe9\x81\x43\xe0\x42\x2c";
/// The variable that holds a nested store with the factory defaults, as (name, GUID).
const DEFAULTS: (&str, &str) = ("StdDefaults", "4599d26f-1a11-49b8-b91f-858745cff824");
const NO_LINK: usize = 0xff_ffff;

/// The wanted UEFI variables in the NVRAM area of the BIOS flash chip, keyed by (name, GUID).
/// None marks a name and GUID with more than one valid record, an unsupported record or a broken
/// chain of links.
pub type Nvram = HashMap<(String, String), Option<Vec<u8>>>;

/// Read the NVRAM store that is in use from the read-only MTD device of the BIOS region.
/// Keep only the wanted variables, as (name, GUID).
pub fn nvram(wanted: &[(String, String)]) -> Result<Nvram, String> {
    let devices: Vec<_> = fs::read_dir(MTD)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| {
            !name.ends_with("ro")
                && fs::read_to_string(format!("{MTD}/{name}/name"))
                    .is_ok_and(|n| n.trim() == "BIOS")
        })
        .collect();
    let device = match &devices[..] {
        [device] => device,
        [] => {
            return Err("Linux shows no MTD device for the BIOS region of the flash chip.".into());
        }
        _ => return Err("Linux shows more than one MTD device with the name BIOS.".into()),
    };
    let path = format!("/dev/{device}ro");
    let file = File::open(&path).map_err(|error| match error.kind() {
        ErrorKind::PermissionDenied => {
            "Some settings need elevated privileges. To read all settings, run sudo uefictl.".into()
        }
        _ => format!("Cannot open {path}: {error}"),
    })?;
    let size = file.metadata().map_err(|e| e.to_string())?.len();
    let size = fs::read_to_string(format!("{MTD}/{device}/size"))
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(size);
    store(&file, size, wanted)
}

/// Find the one NVAR file in use in the firmware volumes, and read its records.
/// Read only the headers of the volumes and of the other files. Ignore a volume with an invalid
/// header, and the rest of a volume after an invalid file header.
fn store(flash: &File, size: u64, wanted: &[(String, String)]) -> Result<Nvram, String> {
    let read = |offset: u64, length: usize| {
        let mut buffer = vec![0; length];
        flash
            .read_exact_at(&mut buffer, offset)
            .map(|()| buffer)
            .map_err(|error| format!("Cannot read the BIOS flash chip: {error}"))
    };
    let mut in_use = Vec::new();
    for base in (0..size).step_by(0x1_0000) {
        let header = read(base, 0x48)?;
        if header[0x10..0x20] != VOLUME || &header[0x28..0x2c] != b"_FVH" {
            continue;
        }
        let length = u64::from_le_bytes(header[0x20..0x28].try_into().unwrap());
        let header_length = u16::from_le_bytes([header[0x30], header[0x31]]);
        // The smallest header has one block map entry and its terminator.
        if header_length < 0x48
            || !header_length.is_multiple_of(2)
            || !(u64::from(header_length)..=size - base).contains(&length)
        {
            continue;
        }
        let checksum = read(base, header_length.into())?
            .as_chunks::<2>()
            .0
            .iter()
            .fold(0u16, |sum, &word| {
                sum.wrapping_add(u16::from_le_bytes(word))
            });
        // EFI_FVB2_ERASE_POLARITY: erased bits read as 1, so file states are inverted.
        let erased = u32::from_le_bytes(header[0x2c..0x30].try_into().unwrap()) & 0x800 != 0;
        if checksum != 0 || !erased {
            continue;
        }
        let mut offset = u64::from(header_length);
        while offset + 24 <= length {
            let file = read(base + offset, 24)?;
            // EFI_FILE_DATA_VALID set, EFI_FILE_DELETED and EFI_FILE_HEADER_INVALID clear.
            let wanted_file = file[..16] == NVAR_FILE && !file[23] & 0x34 == 0x04;
            let file_length = le24(&file[20..]);
            if file_length < 24 || file_length as u64 > length - offset {
                if wanted_file {
                    return Err("The NVRAM store has an invalid length.".into());
                }
                break;
            }
            if wanted_file {
                in_use.push(read(base + offset + 24, file_length - 24)?);
            }
            offset = (offset + file_length as u64).next_multiple_of(8);
        }
    }
    let data = match &in_use[..] {
        [data] => data,
        [] => return Err("The BIOS flash chip has no NVRAM store in use.".into()),
        _ => return Err("The BIOS flash chip has more than one NVRAM store in use.".into()),
    };
    let defaults = (DEFAULTS.0.to_owned(), DEFAULTS.1.to_owned());
    let mut variables = records(data, &[wanted, std::slice::from_ref(&defaults)].concat())?;
    // The store has no record for a variable that was never changed. The firmware then
    // takes the variable from the defaults in the same store.
    if let Some(Some(nested)) = variables.remove(&defaults) {
        for (key, value) in records(&nested, wanted)? {
            variables.entry(key).or_insert(value);
        }
    }
    Ok(variables)
}

/// Parse NVAR records. Each record has the signature NVAR, a 2-byte size, a 3-byte link to its
/// next version and a flag byte. The last record in the chain of links holds the current data.
fn records(data: &[u8], wanted: &[(String, String)]) -> Result<Nvram, String> {
    let invalid = || "The NVRAM store has an unknown record layout.".to_owned();
    let mut headers = BTreeMap::new();
    let mut offset = 0;
    while let Some(header) = data.get(offset..offset + 10) {
        if header.iter().all(|&b| b == 0xff) {
            break;
        }
        let length = usize::from(u16::from_le_bytes([header[4], header[5]]));
        if &header[..4] != b"NVAR" || length < 10 || offset + length > data.len() {
            return Err(invalid());
        }
        headers.insert(offset, (length, le24(&header[6..]), header[9]));
        offset += length;
    }
    let mut variables = Nvram::new();
    for (&start, &(length, mut link, flags)) in &headers {
        // Skip deleted records and data-only updates.
        if flags & 0x88 != 0x80 {
            continue;
        }
        let record = &data[start..start + length];
        let (guid, rest) = if flags & 0x04 != 0 {
            (record.get(10..26).ok_or_else(invalid)?, &record[26..])
        } else {
            // A 1-byte index into the GUID list, which grows down from the end of the store.
            let index = usize::from(*record.get(10).ok_or_else(invalid)?);
            let at = data
                .len()
                .checked_sub(16 * (index + 1))
                .filter(|&at| at >= offset);
            (&data[at.ok_or_else(invalid)?..][..16], &record[11..])
        };
        let (name, value) = if flags & 0x02 != 0 {
            let end = rest.iter().position(|&b| b == 0).ok_or_else(invalid)?;
            (
                String::from_utf8_lossy(&rest[..end]).into_owned(),
                &rest[end + 1..],
            )
        } else {
            let units: Vec<u16> = rest
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&c| u16::from_le_bytes(c))
                .take_while(|&u| u != 0)
                .collect();
            (
                String::from_utf16_lossy(&units),
                rest.get(2 * units.len() + 2..).ok_or_else(invalid)?,
            )
        };
        let key = (name, uuid(guid));
        if !wanted.contains(&key) {
            continue;
        }
        // Records with an extended header, a hardware error or authentication are unsupported.
        let mut current = (flags & 0x70 == 0).then_some(value);
        let mut at = start;
        while current.is_some() && link != NO_LINK {
            at += link;
            match headers.get(&at) {
                Some(&(next_length, next_link, next_flags))
                    if link > 0 && next_flags & 0xf8 == 0x88 =>
                {
                    current = Some(&data[at + 10..at + next_length]);
                    link = next_link;
                }
                _ => {
                    current = None;
                    break;
                }
            }
        }
        variables
            .entry(key)
            .and_modify(|v| *v = None)
            .or_insert(current.map(<[u8]>::to_vec));
    }
    Ok(variables)
}

/// Read a 24-bit little-endian length or link.
fn le24(b: &[u8]) -> usize {
    u32::from_le_bytes([b[0], b[1], b[2], 0]) as usize
}

/// Format an EFI_GUID in its mixed-endian byte order.
fn uuid(b: &[u8]) -> String {
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{}",
        b[3],
        b[2],
        b[1],
        b[0],
        b[5],
        b[4],
        b[7],
        b[6],
        b[8],
        b[9],
        b[10..16]
            .iter()
            .map(|x| format!("{x:02x}"))
            .collect::<String>()
    )
}
