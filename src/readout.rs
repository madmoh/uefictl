//! Turn stored values into the interpreted readout, or show the uninterpreted readout.

use std::collections::HashMap;

use crate::firmware::{self, Identity};
use crate::knowledge::{self, Board, Format, Setting, Source};

#[derive(Clone, Copy)]
enum Value {
    Num(u64),
    Bool(bool),
    Unknown,
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Access {
    Open,
    Unknown,
    Greyed,
    Restricted,
    Hidden,
}

struct Entry {
    path: String,
    value: String,
    access: Access,
}

/// The bytes of each knowledge variable. None when the variable is absent or its layout differs.
struct Values(HashMap<String, Option<Vec<u8>>>);

impl Values {
    fn field(&self, key: &str, offset: usize, width: usize) -> Option<u64> {
        let bytes = self.0.get(key)?.as_ref()?.get(offset..offset + width)?;
        Some(bytes.iter().rev().fold(0, |n, &b| n << 8 | u64::from(b)))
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

    fn access(&self, s: &Setting) -> Access {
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
            Access::Hidden
        } else if route == Some(true) {
            Access::Restricted
        } else if grey == Some(true) {
            Access::Greyed
        } else if hide.is_none() || grey.is_none() || route.is_none() {
            Access::Unknown
        } else {
            Access::Open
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

fn display(s: &Setting, raw: u64) -> String {
    if let Some((_, label)) = s.specials.iter().find(|(code, _)| *code == raw) {
        return label.clone();
    }
    match &s.format {
        Format::Options(options) => {
            let labels: Vec<&str> = options
                .iter()
                .filter(|(code, _)| *code == raw)
                .map(|(_, l)| l.as_str())
                .collect();
            if labels.is_empty() {
                format!("Unknown code {raw}")
            } else {
                labels.join(" | ")
            }
        }
        Format::Hex => format!("0x{raw:0width$X}", width = s.width * 2),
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
    }
}

fn interpreted(board: &Board) -> (Vec<Entry>, Vec<String>) {
    let mut notes = Vec::new();
    let mut values = HashMap::new();
    for v in &board.variables {
        let bytes = match &v.source {
            Source::Efivarfs(name, guid, size) => match firmware::variable(name, guid) {
                Some(data) if data.len() == *size => Some(data),
                Some(data) => {
                    notes.push(format!(
                        "{name} has {} bytes, but the knowledge is for {size} bytes. \
                         uefictl does not interpret the settings in {name}.",
                        data.len()
                    ));
                    None
                }
                None => None,
            },
            Source::Fixed(data) => Some(data.clone()),
            Source::Absent => None,
        };
        values.insert(v.key.clone(), bytes);
    }
    let values = Values(values);
    let entries = board
        .settings
        .iter()
        .filter_map(|s| {
            let raw = values.field(&s.variable, s.offset, s.width)?;
            Some(Entry {
                path: s.paths[0].clone(),
                value: display(s, raw),
                access: values.access(s),
            })
        })
        .collect();
    (entries, notes)
}

fn general() -> Vec<Entry> {
    firmware::boot_order()
        .into_iter()
        .enumerate()
        .map(|(i, d)| Entry {
            path: format!("Boot > Boot Option #{}", i + 1),
            value: d,
            access: Access::Open,
        })
        .collect()
}

pub fn show(all: bool, search: Option<&str>) {
    let id: Identity = firmware::identity();
    if !firmware::uefi() {
        println!(
            "This computer did not start in UEFI mode. uefictl cannot read legacy BIOS settings yet."
        );
        return;
    }
    let Some(board) = knowledge::find(&id.vendor, &id.board, &id.bios) else {
        return uninterpreted(&id);
    };
    let (mut entries, notes) = interpreted(&board);
    entries.extend(general());
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    let needle = search.map(str::to_lowercase);
    entries.retain(|e| {
        (all || e.access < Access::Restricted)
            && needle
                .as_ref()
                .is_none_or(|n| format!("{} {}", e.path, e.value).to_lowercase().contains(n))
    });
    println!("{} {} · BIOS {}", board.vendor, board.name, board.bios);
    for note in notes {
        println!("Note: {note}");
    }
    let split = |e: &Entry| {
        e.path
            .split_once(" > ")
            .map_or((e.path.clone(), String::new()), |(h, r)| {
                (h.into(), r.into())
            })
    };
    for group in entries.chunk_by(|a, b| split(a).0 == split(b).0) {
        let width = group
            .iter()
            .map(|e| split(e).1.chars().count())
            .max()
            .unwrap_or(0)
            .min(64);
        println!("\n{}", split(&group[0]).0);
        for e in group {
            print_entry(e, &split(e).1, width);
        }
    }
}

fn print_entry(e: &Entry, rest: &str, width: usize) {
    let state = match e.access {
        Access::Open => "",
        Access::Unknown => "  (visibility unknown)",
        Access::Greyed => "  (greyed out)",
        Access::Restricted => "  (menu restricted)",
        Access::Hidden => "  (hidden)",
    };
    println!("  {rest:<width$}  {}{state}", e.value);
}

fn uninterpreted(id: &Identity) {
    println!("{} {} · BIOS {}", id.vendor, id.board, id.bios);
    println!("uefictl has no knowledge for this board and BIOS version.");
    println!("This is the uninterpreted readout: the stored values of the setup variables.");
    println!("Run \"uefictl contribute\" to add knowledge for this board.");
    let names = knowledge::setup_variable_names();
    let found = firmware::variables_named(&names);
    if found.is_empty() {
        println!("\nuefictl found no known setup variables in efivarfs.");
    }
    for (name, guid, data) in found {
        println!("\n{name}-{guid}  {} bytes", data.len());
        for (i, row) in data.chunks(16).enumerate() {
            let bytes: Vec<String> = row.iter().map(|b| format!("{b:02x}")).collect();
            println!("  {:04x}  {}", i * 16, bytes.join(" "));
        }
    }
}
