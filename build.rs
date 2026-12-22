//! Embed every docs/*.md into the binary, so it does not depend on the source.

use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=docs");
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("docs");
    let mut docs: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("md"))
        .collect();
    docs.sort();
    let entries: String = docs
        .iter()
        .map(|p| {
            let name = p.file_stem().unwrap().to_str().unwrap();
            format!("    ({name:?}, include_str!({:?})),\n", p.to_str().unwrap())
        })
        .collect();
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("docs.rs");
    fs::write(out, format!("const DOCS: &[(&str, &str)] = &[\n{entries}];\n")).unwrap();
}
