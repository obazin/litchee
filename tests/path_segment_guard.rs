//! Source guard: every dynamic string path segment must be percent-encoded.
//!
//! Caller-supplied path segments are wrapped with `http::segment(...)` and
//! interpolated as positional `{}` placeholders; the only inline *named*
//! interpolations (`{name}`) left in path literals are numeric ids that need no
//! encoding. This test re-reads the `src/api` source and fails if a path literal
//! introduces a named interpolation that is not a known numeric parameter — the
//! signature of a forgotten `http::segment` wrap that could reopen the
//! path-injection class fixed earlier. It catches the omission at CI time
//! without requiring the request layer to be re-architected.

// CLAUDE.md rule 2 scopes the 20-line function cap to src/; integration
// tests sit outside that boundary, so a linear arrange/assert case may
// run long rather than be split for the sake of the count.
#![allow(clippy::too_many_lines)]

use std::fs;
use std::path::{Path, PathBuf};

/// Numeric path parameters that are safe to interpolate without encoding.
const NUMERIC_PATH_PARAMETERS: &[&str] = &["player_id", "days", "seconds", "nb"];

#[test]
fn dynamic_path_segments_are_encoded() {
    let api_directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/api");
    let mut files = Vec::new();
    collect_rs_files(&api_directory, &mut files);
    assert!(
        !files.is_empty(),
        "no source files under {}",
        api_directory.display()
    );

    let mut violations = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).expect("source file is readable");
        scan_file(&text, file, &api_directory, &mut violations);
    }
    assert!(violations.is_empty(), "{}", report(&violations));
}

/// Collects every `.rs` file under `directory`, recursively.
fn collect_rs_files(directory: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("api directory is readable") {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

/// Records every non-allowlisted named path interpolation in `text`.
fn scan_file(text: &str, file: &Path, api_directory: &Path, out: &mut Vec<String>) {
    let relative = file.strip_prefix(api_directory).unwrap_or(file);
    for (index, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("//") {
            continue; // skip comments / doc lines (they hold API-doc path templates)
        }
        for name in named_path_interpolations(line) {
            if !NUMERIC_PATH_PARAMETERS.contains(&name.as_str()) {
                out.push(format!("{}:{}: {{{name}}}", relative.display(), index + 1));
            }
        }
    }
}

/// Names of `{name}` interpolations inside path string literals (those starting
/// with `/`) on one line. Positional `{}` and escaped `{{` are ignored.
fn named_path_interpolations(line: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = line;
    while let Some(position) = rest.find("\"/") {
        rest = &rest[position + 1..]; // start at the leading '/'
        let end = rest.find('"').unwrap_or(rest.len());
        extract_named(&rest[..end], &mut names);
        rest = &rest[end..];
    }
    names
}

/// Pulls identifier-style `{name}` placeholders out of a single literal.
fn extract_named(literal: &str, names: &mut Vec<String>) {
    let mut rest = literal;
    while let Some(open) = rest.find('{') {
        rest = &rest[open + 1..];
        if let Some(stripped) = rest.strip_prefix('{') {
            rest = stripped; // escaped "{{"
            continue;
        }
        let Some(close) = rest.find('}') else { break };
        let identifier: String = rest[..close]
            .chars()
            .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
            .collect();
        if identifier
            .starts_with(|character: char| character.is_ascii_alphabetic() || character == '_')
        {
            names.push(identifier);
        }
        rest = &rest[close + 1..];
    }
}

/// Builds the failure message listing every violation.
fn report(violations: &[String]) -> String {
    format!(
        "unencoded dynamic path segment(s) found — wrap the value with \
         `http::segment(...)` and a positional `{{}}` placeholder, or, if it is \
         a numeric id, add it to NUMERIC_PATH_PARAMETERS:\n{}",
        violations.join("\n")
    )
}
