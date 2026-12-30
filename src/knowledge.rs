//! Parse the knowledge files that build.rs compiles into the program.
//! The format is described in guides/knowledge.md.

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
    /// A UEFI variable in the NVRAM area of the BIOS flash chip: name, GUID and layout size.
    Nvram(String, String, usize),
    /// A condition input from evidence that is the same on each identical computer, whatever its settings.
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
    /// Conditions with the effective value that applies when the condition is true.
    pub effective: Vec<(String, String)>,
    pub hide: Vec<String>,
    pub grey: Vec<String>,
    pub routes: Vec<String>,
}

pub enum Format {
    Options(Vec<(u64, String)>),
    Hex,
    /// UCS-2 text that ends at the first zero character.
    Text,
    /// The setup menu calculates the value that it shows. The stored value has no meaning.
    Calculated,
    Number {
        factor: f64,
        base: f64,
        decimals: i32,
        prefix: String,
        unit: String,
    },
}

pub fn parse(text: &str) -> Board {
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
            ("nvram", _) => board.variables.push(Variable {
                key: f[1].into(),
                source: Source::Nvram(f[2].into(), f[3].into(), f[4].parse().unwrap()),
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
                effective: Vec::new(),
                hide: Vec::new(),
                grey: Vec::new(),
                routes: Vec::new(),
            }),
            ("path", Some(s)) => s.paths.push(f[1].into()),
            ("type", Some(s)) => {
                s.format = match f[1] {
                    "option" => Format::Options(Vec::new()),
                    "hex" => Format::Hex,
                    "text" => Format::Text,
                    "calculated" => Format::Calculated,
                    "number" => Format::Number {
                        factor: f[2].parse().unwrap(),
                        base: f[3].parse().unwrap(),
                        decimals: f[4].parse().unwrap(),
                        prefix: f[5].into(),
                        unit: f[6].into(),
                    },
                    other => panic!("unknown setting type {other}"),
                }
            }
            ("option", Some(s)) => {
                if let Format::Options(options) = &mut s.format {
                    options.push((f[1].parse().unwrap(), f[2].into()));
                }
            }
            ("special", Some(s)) => s.specials.push((f[1].parse().unwrap(), f[2].into())),
            ("effective", Some(s)) => s.effective.push((f[1].into(), f[2].into())),
            ("hide", Some(s)) => s.hide.push(f[1].into()),
            ("grey", Some(s)) => s.grey.push(f[1].into()),
            ("route", Some(s)) => s.routes.push(f[1].into()),
            ("setupvar", None) if f.len() == 2 => (),
            (other, _) => panic!("unexpected line type {other}"),
        }
    }
    for s in &board.settings {
        assert!(
            !s.paths.is_empty()
                && (matches!(s.format, Format::Text) || (1..=8).contains(&s.width))
                && board.variables.iter().any(|v| v.key == s.variable),
            "invalid setting {} at offset {}",
            s.variable,
            s.offset
        );
    }
    board
}

fn hex(text: &str) -> Vec<u8> {
    assert!(
        text.len().is_multiple_of(2) && text.bytes().all(|b| b.is_ascii_hexdigit()),
        "invalid fixed bytes {text}"
    );
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}
