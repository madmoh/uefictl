//! Read the board identity from SMBIOS and stored values from efivarfs. Nothing here writes.

use std::fs;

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
    let units: Vec<u16> = data
        .get(6..)?
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&c| u16::from_le_bytes(c))
        .take_while(|&u| u != 0)
        .collect();
    String::from_utf16(&units).ok()
}
