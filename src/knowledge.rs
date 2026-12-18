//! Parse the knowledge files that build.rs compiles into the program.
//! The format is described in guides/knowledge.md.

include!(concat!(env!("OUT_DIR"), "/knowledge.rs"));

pub struct Board {
    pub vendor: String,
    pub name: String,
    pub bios: String,
    pub variables: Vec<Variable>,
    pub settings: Vec<Setting>,
}

pub struct Variable {
    pub key: String,
    pub source: Source,
}

pub enum Source {
    /// A UEFI variable in efivarfs: name, GUID and the size of the known variable layout.
    Efivarfs(String, String, usize),
    /// Bytes that are not available after the operating system starts, taken from evidence.
    Fixed(Vec<u8>),
    /// Not available. Conditions that use it stay unknown.
    Absent,
}

pub struct Setting {
    pub variable: String,
    pub offset: usize,
    pub width: usize,
    pub paths: Vec<String>,
    pub format: Format,
    pub specials: Vec<(u64, String)>,
    pub hide: Vec<String>,
    pub grey: Vec<String>,
    pub routes: Vec<String>,
}

pub enum Format {
    Options(Vec<(u64, String)>),
    Hex,
    Number {
        factor: f64,
        base: f64,
        decimals: i32,
        prefix: String,
        unit: String,
    },
}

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

fn parse(text: &str) -> Board {
    let mut board = Board {
        vendor: String::new(),
        name: String::new(),
        bios: String::new(),
        variables: Vec::new(),
        settings: Vec::new(),
    };
    for line in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let f: Vec<&str> = line.split('\t').collect();
        let setting = board.settings.last_mut();
        match (f[0], setting) {
            ("board", _) => {
                board.vendor = f[1].into();
                board.name = f[2].into();
                board.bios = f[3].into();
            }
            ("variable", _) => board.variables.push(Variable {
                key: f[1].into(),
                source: Source::Efivarfs(f[2].into(), f[3].into(), f[4].parse().unwrap()),
            }),
            ("fixed", _) => board.variables.push(Variable {
                key: f[1].into(),
                source: Source::Fixed(hex(f[2])),
            }),
            ("absent", _) => board.variables.push(Variable {
                key: f[1].into(),
                source: Source::Absent,
            }),
            ("setting", _) => board.settings.push(Setting {
                variable: f[1].into(),
                offset: f[2].parse().unwrap(),
                width: f[3].parse().unwrap(),
                paths: Vec::new(),
                format: Format::Options(Vec::new()),
                specials: Vec::new(),
                hide: Vec::new(),
                grey: Vec::new(),
                routes: Vec::new(),
            }),
            ("path", Some(s)) => s.paths.push(f[1].into()),
            ("type", Some(s)) => {
                s.format = match f[1] {
                    "option" => Format::Options(Vec::new()),
                    "hex" => Format::Hex,
                    _ => Format::Number {
                        factor: f[2].parse().unwrap(),
                        base: f[3].parse().unwrap(),
                        decimals: f[4].parse().unwrap(),
                        prefix: f[5].into(),
                        unit: f[6].into(),
                    },
                }
            }
            ("option", Some(s)) => {
                if let Format::Options(options) = &mut s.format {
                    options.push((f[1].parse().unwrap(), f[2].into()));
                }
            }
            ("special", Some(s)) => s.specials.push((f[1].parse().unwrap(), f[2].into())),
            ("hide", Some(s)) => s.hide.push(f[1].into()),
            ("grey", Some(s)) => s.grey.push(f[1].into()),
            ("route", Some(s)) => s.routes.push(f[1].into()),
            (other, _) => panic!(
                "knowledge for {} {}: unknown line type {other}",
                board.name, board.bios
            ),
        }
    }
    board
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}
