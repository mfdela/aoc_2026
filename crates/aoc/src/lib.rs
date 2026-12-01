//! Tiny shared helpers for Advent of Code 2026.
//!
//! Input files live next to the day crate's `Cargo.toml`, so they resolve the
//! same whether you `cargo run -p dayNN` from the workspace root or from
//! inside the day directory.

use std::path::{Path, PathBuf};

/// Directory of the *calling* crate. Pass `env!("CARGO_MANIFEST_DIR")`.
fn resolve(manifest_dir: &str, name: &str) -> PathBuf {
    Path::new(manifest_dir).join(name)
}

fn read(manifest_dir: &str, name: &str) -> String {
    let path = resolve(manifest_dir, name);
    match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {}: {e}", path.display());
            eprintln!("hint:  ./aoc fetch <day>   (needs AOC_SESSION in .env)");
            std::process::exit(1);
        }
    }
}

/// Raw part-1 input, trailing newline stripped.
pub fn part1_input(manifest_dir: &str) -> String {
    read(manifest_dir, "p1.txt")
        .trim_end_matches('\n')
        .to_string()
}

/// Raw part-2 input, trailing newline stripped.
pub fn part2_input(manifest_dir: &str) -> String {
    read(manifest_dir, "p2.txt")
        .trim_end_matches('\n')
        .to_string()
}

/// `input!()` -> (part1 text, part2 text) for the current crate.
#[macro_export]
macro_rules! inputs {
    () => {
        (
            $crate::part1_input(env!("CARGO_MANIFEST_DIR")),
            $crate::part2_input(env!("CARGO_MANIFEST_DIR")),
        )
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

/// Non-empty lines, trimmed of trailing `\r`.
pub fn lines(s: &str) -> Vec<&str> {
    s.lines().map(|l| l.trim_end_matches('\r')).collect()
}
