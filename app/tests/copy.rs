//! Fails on the obvious writing tells in source; see docs/design.md.
#![allow(clippy::unwrap_used, reason = "a missing file should fail the test")]

use std::fs;
use std::path::{Path, PathBuf};

const ROOTS: [&str; 3] = ["src", "../crates/core/src", "../crates/probe/src"];

const DASHES: [char; 2] = ['\u{2013}', '\u{2014}'];

const STOCK: [&str; 17] = [
    "delve",
    "seamless",
    "seamlessly",
    "effortless",
    "effortlessly",
    "elevate",
    "empower",
    "supercharge",
    "game-changer",
    "tapestry",
    "testament",
    "vibrant",
    "pivotal",
    "showcase",
    "it's worth noting",
    "in conclusion",
    "let's dive",
];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn lines() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![];
    for dir in ROOTS {
        rust_files(&root.join(dir), &mut files);
    }
    files
        .iter()
        .flat_map(|path| {
            let text = fs::read_to_string(path).unwrap();
            let name = path.display().to_string();
            text.lines()
                .enumerate()
                .map(|(i, line)| (format!("{name}:{}", i + 1), line.to_owned()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// `phrase` as whole words in `line`, ignoring case.
fn has_phrase(line: &str, phrase: &str) -> bool {
    let line = line.to_lowercase();
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    line.match_indices(phrase).any(|(i, _)| {
        !word(line[..i].chars().next_back()) && !word(line[i + phrase.len()..].chars().next())
    })
}

#[test]
fn finds_source_files() {
    assert!(lines().len() > 500);
}

#[test]
fn no_em_or_en_dashes() {
    let bad: Vec<_> = lines()
        .into_iter()
        .filter(|(_, l)| l.contains(DASHES))
        .map(|(at, l)| format!("{at}: {}", l.trim()))
        .collect();
    assert!(bad.is_empty(), "dashes:\n{}", bad.join("\n"));
}

#[test]
fn no_stock_words() {
    let bad: Vec<_> = lines()
        .into_iter()
        .filter(|(_, l)| STOCK.iter().any(|w| has_phrase(l, w)))
        .map(|(at, l)| format!("{at}: {}", l.trim()))
        .collect();
    assert!(bad.is_empty(), "stock words:\n{}", bad.join("\n"));
}

#[test]
fn whole_words_only() {
    assert!(has_phrase("A pivotal moment", "pivotal"));
    assert!(!has_phrase("showcased_item", "showcase"));
}
