//! Turn stored values into the interpreted readout, or show the uninterpreted readout.

use serde::Serialize;
use serde_saphyr::{FlowMap, ser_options, to_io_writer_with_options};
use std::collections::{BTreeMap, HashMap};

use crate::knowledge::{Board, Format, Setting, Source};
use crate::{catalog, firmware};

#[derive(Clone, Copy)]
enum Value {
    Num(u64),
    Bool(bool),
    Unknown,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
enum Status {
    Visible,
    #[serde(rename = "greyed out")]
    Greyed,
    #[serde(rename = "visibility unknown")]
    Unknown,
    #[serde(rename = "menu restricted")]
    Restricted,
    Hidden,
}

use Status::*;

#[derive(Serialize)]
struct Readout<'a> {
    vendor: String,
    board: String,
    bios_version: String,
    boot_order: Vec<FlowMap<BootEntry>>,
    #[serde(flatten)]
    data: Data<'a>,
}

#[derive(Serialize)]
struct BootEntry {
    id: String,
    description: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "readout", rename_all = "lowercase")]
enum Data<'a> {
    Interpreted {
        status_counts: BTreeMap<Status, usize>,
        settings: Vec<FlowMap<Row<'a>>>,
    },
    Uninterpreted {
        note: &'static str,
        variables: Vec<Variable>,
    },
}

#[derive(Serialize)]
struct Variable {
    name: String,
    guid: String,
    size_bytes: usize,
    bytes: BTreeMap<String, String>,
}

#[derive(Serialize)]
struct Row<'a> {
    setting: &'a str,
    displayed_value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    effective_value: Option<&'a str>,
    status: Status,
    menu: &'a str,
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    stored_value: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    possible_values: Vec<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<&'static str>,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    other_paths: &'a [String],
}

/// The bytes of each knowledge variable. None when the variable is absent or its layout differs.
struct Values(HashMap<String, Option<Vec<u8>>>);

impl Values {
    fn bytes(&self, key: &str, offset: usize, width: usize) -> Option<&[u8]> {
        self.0.get(key)?.as_ref()?.get(offset..offset + width)
    }

    fn field(&self, key: &str, offset: usize, width: usize) -> Option<u64> {
        self.bytes(key, offset, width).map(number)
    }

    /// Evaluate a condition in postfix form. The result is None when an input is unknown.
    fn eval(&self, expr: &str) -> Option<bool> {
        let mut stack: Vec<Value> = Vec::new();
        for token in expr.split(' ') {
            let value = if let Some(reference) = token.strip_prefix('@') {
                let mut parts = reference.rsplitn(3, ':');
                let width = parts.next()?.parse().ok()?;
                let offset = parts.next()?.parse().ok()?;
                self.field(parts.next()?, offset, width)
                    .map_or(Value::Unknown, Value::Num)
            } else if let Ok(n) = token.parse() {
                Value::Num(n)
            } else {
                match token {
                    "true" => Value::Bool(true),
                    "false" => Value::Bool(false),
                    "?" => Value::Unknown,
                    "not" => match stack.pop()? {
                        Value::Bool(b) => Value::Bool(!b),
                        _ => Value::Unknown,
                    },
                    op => {
                        let right = stack.pop()?;
                        let left = stack.pop()?;
                        binary(op, left, right)?
                    }
                }
            };
            stack.push(value);
        }
        match stack[..] {
            [Value::Bool(b)] => Some(b),
            [Value::Num(n)] => Some(n != 0),
            _ => None,
        }
    }

    fn status(&self, s: &Setting) -> Status {
        let any = |exprs: &[String]| {
            let results: Vec<_> = exprs.iter().map(|e| self.eval(e)).collect();
            if results.contains(&Some(true)) {
                Some(true)
            } else if results.contains(&None) {
                None
            } else {
                Some(false)
            }
        };
        let routes: Vec<_> = s.routes.iter().map(|e| self.eval(e)).collect();
        let route = if routes.is_empty() || routes.contains(&Some(false)) {
            Some(false)
        } else if routes.iter().all(|r| *r == Some(true)) {
            Some(true)
        } else {
            None
        };
        let (hide, grey) = (any(&s.hide), any(&s.grey));
        if hide == Some(true) {
            Hidden
        } else if route == Some(true) {
            Restricted
        } else if grey == Some(true) {
            Greyed
        } else if hide.is_none() || grey.is_none() || route.is_none() {
            Unknown
        } else {
            Visible
        }
    }
}

fn binary(op: &str, left: Value, right: Value) -> Option<Value> {
    let truth = |v| match v {
        Value::Bool(b) => Some(b),
        Value::Num(n) => Some(n != 0),
        Value::Unknown => None,
    };
    let number = |v| match v {
        Value::Bool(b) => Some(u64::from(b)),
        Value::Num(n) => Some(n),
        Value::Unknown => None,
    };
    if op == "and" || op == "or" {
        let decisive = op == "or";
        let (a, b) = (truth(left), truth(right));
        return Some(if a == Some(decisive) || b == Some(decisive) {
            Value::Bool(decisive)
        } else if a.is_some() && b.is_some() {
            Value::Bool(!decisive)
        } else {
            Value::Unknown
        });
    }
    let (Some(a), Some(b)) = (number(left), number(right)) else {
        return Some(Value::Unknown);
    };
    Some(Value::Bool(match op {
        "eq" => a == b,
        "ne" => a != b,
        "gt" => a > b,
        "ge" => a >= b,
        "lt" => a < b,
        "le" => a <= b,
        _ => return None,
    }))
}

fn number(bytes: &[u8]) -> u64 {
    bytes.iter().rev().fold(0, |n, &b| n << 8 | u64::from(b))
}

fn hex(code: u64, width: usize) -> String {
    format!("0x{code:0digits$X}", digits = width * 2)
}

/// The displayed value, or a note with the matching labels when there is none.
fn display<'a>(s: &'a Setting, bytes: &[u8]) -> Result<String, (&'static str, Vec<&'a str>)> {
    let raw = number(bytes);
    if let Some((_, label)) = s.specials.iter().find(|(code, _)| *code == raw) {
        return Ok(label.clone());
    }
    Ok(match &s.format {
        Format::Options(options) => {
            let labels: Vec<_> = options
                .iter()
                .filter(|(code, _)| *code == raw)
                .map(|(_, label)| label.as_str())
                .collect();
            match labels.as_slice() {
                [label] => label.to_string(),
                [] => return Err(("The knowledge has no label for the stored value.", labels)),
                _ => return Err(("The stored value has more than one label.", labels)),
            }
        }
        Format::Calculated => {
            return Err((
                "The setup menu calculates the value that it shows.",
                Vec::new(),
            ));
        }
        Format::Hex => hex(raw, s.width),
        Format::Text => firmware::text(bytes),
        Format::Number {
            factor,
            base,
            decimals,
            prefix,
            unit,
        } => {
            let value = base + factor * raw as f64;
            let mut text = format!("{value:.prec$}", prec = (*decimals).max(0) as usize);
            if *decimals < 0 {
                text = format!("{value:.6}")
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_owned();
            }
            let space = if unit.is_empty() { "" } else { " " };
            format!("{prefix}{text}{space}{unit}")
        }
    })
}

fn read_values(board: &Board) -> Values {
    let wanted: Vec<_> = board
        .variables
        .iter()
        .filter_map(|v| match &v.source {
            Source::Nvram(name, guid, _) => Some((name.clone(), guid.clone())),
            _ => None,
        })
        .collect();
    let nvram = (!wanted.is_empty())
        .then(|| firmware::nvram(&wanted))
        .and_then(|store| store.map_err(|error| eprintln!("{error}")).ok());
    let mut values = HashMap::new();
    for v in &board.variables {
        let (name, data, size) = match &v.source {
            Source::Efivarfs(name, guid, size) => (name, firmware::variable(name, guid), size),
            Source::Nvram(name, guid, size) => {
                let data = nvram
                    .as_ref()
                    .and_then(|store| store.get(&(name.clone(), guid.clone())));
                if data.is_some_and(Option::is_none) {
                    eprintln!(
                        "The NVRAM store has no single supported record of {name}. uefictl does not interpret it."
                    );
                }
                (name, data.cloned().flatten(), size)
            }
            Source::Fixed(data) => {
                values.insert(v.key.clone(), Some(data.clone()));
                continue;
            }
            Source::Absent => {
                values.insert(v.key.clone(), None);
                continue;
            }
        };
        let bytes = match data {
            Some(data) if data.len() == *size => Some(data),
            Some(data) => {
                eprintln!(
                    "{name} has {} bytes, but the knowledge is for {size} bytes. \
                     uefictl does not interpret the settings in {name}.",
                    data.len()
                );
                None
            }
            None => None,
        };
        values.insert(v.key.clone(), bytes);
    }
    Values(values)
}

pub fn show() {
    if !firmware::uefi() {
        eprintln!("Start Linux in UEFI mode to read firmware settings.");
        std::process::exit(1);
    }
    let id = firmware::identity();
    let board = catalog::find(&id.vendor, &id.board, &id.bios);
    let boot_order = firmware::boot_order()
        .into_iter()
        .map(|(id, description)| FlowMap(BootEntry { id, description }))
        .collect();
    let readout = Readout {
        vendor: id.vendor,
        board: id.board,
        bios_version: id.bios,
        boot_order,
        data: match board.as_ref() {
            Some(board) => interpreted(board),
            None => uninterpreted(),
        },
    };
    let options = ser_options! { prefer_block_scalars: false };
    if let Err(error) = to_io_writer_with_options(&mut std::io::stdout().lock(), &readout, options)
    {
        eprintln!("Cannot write the readout: {error}");
        std::process::exit(1);
    }
}

fn interpreted(board: &Board) -> Data<'_> {
    let values = read_values(board);
    let mut instances = HashMap::new();
    let mut settings = Vec::with_capacity(board.settings.len());
    let mut status_counts =
        BTreeMap::from([Visible, Greyed, Unknown, Restricted, Hidden].map(|status| (status, 0)));
    for s in &board.settings {
        let key = (&s.variable, s.offset, s.width);
        let instance = instances.entry(key).or_insert(0usize);
        *instance += 1;
        let status = values.status(s);
        *status_counts.entry(status).or_default() += 1;
        let path = &s.paths[0];
        let (menu, setting) = path.rsplit_once(" > ").unwrap_or(("Setup", path));
        let bytes = values.bytes(&s.variable, s.offset, s.width);
        let (value, note, possible_values) = match bytes.map(|bytes| display(s, bytes)) {
            Some(Ok(value)) => (Some(value), None, Vec::new()),
            Some(Err((note, labels))) => (None, Some(note), labels),
            None => (None, Some("The stored value is unavailable."), Vec::new()),
        };
        let effective = s
            .effective
            .iter()
            .find(|(e, _)| values.eval(e) == Some(true));
        settings.push(FlowMap(Row {
            setting,
            stored_value: bytes
                .filter(|_| value.is_none())
                .map(|bytes| hex(number(bytes), s.width)),
            displayed_value: value,
            effective_value: effective.map(|(_, label)| label.as_str()),
            possible_values,
            note,
            status,
            menu,
            id: format!("{}:{}:{}:{instance}", s.variable, s.offset, s.width),
            other_paths: &s.paths[1..],
        }));
    }
    settings.sort_by(|FlowMap(a), FlowMap(b)| {
        let key = |row: &Row| (row.status, row.menu.starts_with("Firmware forms > "));
        key(a)
            .cmp(&key(b))
            .then_with(|| a.menu.cmp(b.menu))
            .then_with(|| a.setting.cmp(b.setting))
    });
    Data::Interpreted {
        status_counts,
        settings,
    }
}

fn uninterpreted() -> Data<'static> {
    let variables = firmware::variables_named(&catalog::setup_variable_names())
        .into_iter()
        .map(|(name, guid, data)| {
            let bytes = data
                .chunks(16)
                .enumerate()
                .map(|(i, row)| {
                    let hex: Vec<_> = row.iter().map(|byte| format!("{byte:02x}")).collect();
                    (format!("0x{:04x}", i * 16), hex.join(" "))
                })
                .collect();
            Variable {
                name,
                guid,
                size_bytes: data.len(),
                bytes,
            }
        })
        .collect();
    Data::Uninterpreted {
        note: "No knowledge for this board and BIOS version. Run uefictl contribute to add it.",
        variables,
    }
}
