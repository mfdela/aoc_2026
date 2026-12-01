//! Tiny shared helpers for Advent of Code 2026.
//!
//! The input file lives next to the day crate's `Cargo.toml`, so it resolves
//! the same whether you `cargo run -p dayNN` from the workspace root or from
//! inside the day directory.
//!
//! AoC serves one input per day, shared by both parts, so there is exactly one
//! `input.txt` per day.

use std::path::Path;

fn read(manifest_dir: &str, name: &str) -> String {
    let path = Path::new(manifest_dir).join(name);
    match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {}: {e}", path.display());
            eprintln!("hint:  ./aoc fetch <day>   (needs AOC_SESSION in .env)");
            std::process::exit(1);
        }
    }
}

/// Raw puzzle input for the day, trailing newline stripped.
pub fn input(manifest_dir: &str) -> String {
    read(manifest_dir, "input.txt")
        .trim_end_matches('\n')
        .to_string()
}

/// `input!()` -> the current crate's `input.txt` as a `String`.
#[macro_export]
macro_rules! input {
    () => {
        $crate::input(env!("CARGO_MANIFEST_DIR"))
    };
}

/// Parse every whitespace-separated token as `T`, panicking on bad tokens.
pub fn parse_all<T: std::str::FromStr>(s: &str) -> Vec<T>
where
    T::Err: std::fmt::Debug,
{
    s.split_whitespace()
        .map(|t| t.parse::<T>().expect("parse"))
        .collect()
}

/// Lines, trimmed of trailing `\r`.
pub fn lines(s: &str) -> Vec<&str> {
    s.lines().map(|l| l.trim_end_matches('\r')).collect()
}
