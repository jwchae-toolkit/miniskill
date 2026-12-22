//! Recommend skill documents for a task.
//! `query <term>...`: rank documents by case-insensitive matches of any term.
//! A match in the name counts NAME_WEIGHT, each occurrence in the body counts 1.
//! `show <name>`: print a document.
//! Documents are docs/*.md, embedded at build time; reinstall after editing them.

use std::process::exit;

include!(concat!(env!("OUT_DIR"), "/docs.rs"));

const NAME_WEIGHT: usize = 10;
const USAGE: &str = "usage: tk miniskill <command>
  query <term>...  print matching documents, best first: <score> <name> <matched terms>
                   a document matches if any term occurs in its name or body (case-insensitive)
  show <name>      print a document";

fn fail(msg: &str) -> ! {
    eprintln!("tk miniskill: {msg}");
    exit(2);
}

/// Score and matched terms of one document.
fn score(name: &str, body: &str, terms: &[String]) -> (usize, Vec<String>) {
    let (name, body) = (name.to_lowercase(), body.to_lowercase());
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

fn query(terms: &[&str]) {
    let terms: Vec<String> = terms.iter().map(|t| t.to_lowercase()).filter(|t| !t.is_empty()).collect();
    if terms.is_empty() {
        fail("empty terms");
    }
    let mut hits: Vec<(usize, &str, Vec<String>)> = DOCS
        .iter()
        .map(|(name, body)| {
            let (s, m) = score(name, body, &terms);
            (s, *name, m)
        })
        .filter(|(s, _, _)| *s > 0)
        .collect();
    if hits.is_empty() {
        exit(1);
    }
    hits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
    for (s, name, m) in hits {
        println!("{s} {name} {}", m.join(","));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["query", terms @ ..] if !terms.is_empty() => query(terms),
        ["show", name] => match DOCS.iter().find(|(n, _)| n == name) {
            Some((_, body)) => print!("{body}"),
            None => fail(&format!("no such document: {name}")),
        },
        _ => {
            eprintln!("{USAGE}");
            exit(2);
        }
    }
}
