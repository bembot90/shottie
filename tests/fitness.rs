//! The fitness tests: the size budgets and the no-unused-dependencies rule
//! of `AGENTS.md`, read from the source. Functions are held by clippy's
//! `too_many_lines` (`clippy.toml`), files here. A failure names the rule
//! the code breaks; the rule is never loosened to make it pass.

use std::fs;
use std::path::{Path, PathBuf};

const RULES: &str = "AGENTS.md, Size budgets";

#[test]
fn files_keep_their_size_budget() {
    for file in rs_files(&root().join("src")) {
        let lines = without_tests(&fs::read_to_string(&file).unwrap_or_default())
            .lines()
            .count();
        assert!(
            lines <= 600,
            "{} has {lines} lines besides its inline tests; a file has at most 600 ({RULES})",
            file.display()
        );
    }
}

#[test]
fn every_dependency_is_used() {
    let manifest = fs::read_to_string(root().join("Cargo.toml")).unwrap_or_default();
    let source: String = rs_files(&root().join("src"))
        .iter()
        .map(|f| fs::read_to_string(f).unwrap_or_default())
        .collect();
    let deps = manifest
        .split("[dependencies]\n")
        .nth(1)
        .and_then(|rest| rest.split("\n[").next())
        .unwrap_or_default();
    for line in deps.lines().filter(|l| !l.is_empty()) {
        let name = line.split(' ').next().unwrap_or_default().replace('-', "_");
        assert!(
            source.match_indices(&format!("{name}::")).any(|(at, _)| {
                source[..at]
                    .chars()
                    .next_back()
                    .is_none_or(|b| !(b.is_alphanumeric() || b == '_'))
            }),
            "shottie depends on `{name}` but its source never names `{name}::`: no unused dependencies ({RULES})"
        );
    }
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// `text` without its top-level `#[cfg(test)] mod … { }` block, which
/// rustfmt closes with a `}` at the start of a line.
fn without_tests(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut kept = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let opens_tests = lines[i] == "#[cfg(test)]"
            && lines.get(i + 1).is_some_and(|l| {
                !l.starts_with(' ') && l.ends_with(" {") && l.split_whitespace().any(|w| w == "mod")
            });
        if opens_tests {
            while i < lines.len() && lines[i] != "}" {
                i += 1;
            }
        } else {
            kept.push(lines[i]);
        }
        i += 1;
    }
    kept.join("\n")
}

fn rs_files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(rs_files(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
    found
}
