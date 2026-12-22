//! Recommend skill documents for a task.
//! `query <term>...`: rank the .md files at the repo root by case-insensitive
//! matches of any term. A match in the file name counts NAME_WEIGHT, each
//! occurrence in the body counts 1. Documents are read at run time from the
//! repo this binary was built from, so edits need no rebuild.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

const DOCS_DIR: &str = env!("CARGO_MANIFEST_DIR");
const NAME_WEIGHT: usize = 10;
const USAGE: &str = "usage: tk miniskill query <term>...
  prints matching skill documents, best first: <score> <path> <matched terms>
  a document matches if any term occurs in its file name or body (case-insensitive)";

fn fail(msg: &str) -> ! {
    eprintln!("tk miniskill: {msg}");
    exit(2);
}

fn docs() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(DOCS_DIR)
        .unwrap_or_else(|e| fail(&format!("cannot read {DOCS_DIR}: {e}")))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("md"))
        .collect();
    out.sort();
    out
}

/// Score and matched terms of one document.
fn score(path: &Path, terms: &[String]) -> (usize, Vec<String>) {
    let name = path.file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
    let body = fs::read_to_string(path)
        .unwrap_or_else(|e| fail(&format!("cannot read {}: {e}", path.display())))
        .to_lowercase();
    let mut total = 0;
    let mut matched = Vec::new();
    for t in terms {
        let s = if name.contains(t.as_str()) { NAME_WEIGHT } else { 0 } + body.matches(t.as_str()).count();
        if s > 0 {
            total += s;
            matched.push(t.clone());
        }
    }
    (total, matched)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let terms: Vec<String> = match args.split_first() {
        Some((cmd, rest)) if cmd == "query" && !rest.is_empty() => {
            rest.iter().map(|t| t.to_lowercase()).filter(|t| !t.is_empty()).collect()
        }
        _ => {
            eprintln!("{USAGE}");
            exit(2);
        }
    };
    if terms.is_empty() {
        fail("empty terms");
    }

    let mut hits: Vec<(usize, PathBuf, Vec<String>)> = docs()
        .into_iter()
        .map(|p| {
            let (s, m) = score(&p, &terms);
            (s, p, m)
        })
        .filter(|(s, _, _)| *s > 0)
        .collect();
    if hits.is_empty() {
        exit(1);
    }
    hits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    for (s, p, m) in hits {
        println!("{s} {} {}", p.display(), m.join(","));
    }
}
