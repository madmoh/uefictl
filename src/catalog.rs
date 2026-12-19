use crate::knowledge::{Board, parse};

include!(concat!(env!("OUT_DIR"), "/knowledge.rs"));

/// Names of UEFI variables that hold setup settings on common firmware.
/// The uninterpreted readout shows only these.
pub fn setup_variable_names() -> Vec<&'static str> {
    FILES
        .iter()
        .flat_map(|f| f.lines())
        .filter_map(|l| l.strip_prefix("setupvar\t"))
        .collect()
}

pub fn find(vendor: &str, name: &str, bios: &str) -> Option<Board> {
    FILES.iter().find_map(|text| {
        let first = text.lines().find(|l| l.starts_with("board\t"))?;
        let f: Vec<&str> = first.split('\t').collect();
        (f[1..] == [vendor, name, bios]).then(|| parse(text))
    })
}
