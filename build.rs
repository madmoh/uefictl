//! Compile every file in knowledge/ into the program, so a contribution adds a file and changes no code.

use std::{env, fs, path::Path};

#[path = "src/knowledge.rs"]
pub mod knowledge;

fn collect(dir: &Path, files: &mut Vec<String>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|e| e == "txt") {
            eprintln!("Checking {}", path.display());
            knowledge::parse(&fs::read_to_string(&path).unwrap());
            files.push(path.to_str().unwrap().to_owned());
        }
    }
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("knowledge");
    println!("cargo::rerun-if-changed={}", root.display());
    println!("cargo::rerun-if-changed=src/knowledge.rs");
    let mut files = Vec::new();
    collect(&root, &mut files);
    let items: String = files
        .iter()
        .map(|f| format!("    include_str!({f:?}),\n"))
        .collect();
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("knowledge.rs");
    fs::write(out, format!("pub static FILES: &[&str] = &[\n{items}];\n")).unwrap();
}
