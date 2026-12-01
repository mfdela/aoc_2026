#!/usr/bin/env bash
# Scaffold days/dayNN as a workspace member (idempotent).
#   scripts/new_day.sh 7
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

[[ $# -ge 1 ]] || die "usage: $(basename "$0") <day>"
n="$(day_num "$1")"
dir="$(day_dir "$n")"
crate="$(day_crate "$n")"

if [[ -f "$dir/Cargo.toml" ]]; then
  info "$crate already exists at ${dir#$ROOT/}"
  exit 0
fi

mkdir -p "$dir/src"

cat > "$dir/Cargo.toml" <<EOF
[package]
name = "$crate"
edition.workspace = true
version.workspace = true
publish.workspace = true

[dependencies]
aoc.workspace = true
EOF

cat > "$dir/src/main.rs" <<EOF
//! Advent of Code $YEAR - Day $n
//! https://adventofcode.com/$YEAR/day/$n

fn part1(input: &str) -> impl std::fmt::Display {
    let _ = aoc::lines(input);
    "todo"
}

fn part2(input: &str) -> impl std::fmt::Display {
    let _ = aoc::lines(input);
    "todo"
}

fn main() {
    let input = aoc::input!();
    let t = std::time::Instant::now();
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
    eprintln!("({:.2?})", t.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\\
";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE).to_string(), "todo");
    }
}
EOF

cat > "$dir/README.md" <<EOF
# Day $n

https://adventofcode.com/$YEAR/day/$n

| part | answer | notes |
| ---- | ------ | ----- |
| 1    |        |       |
| 2    |        |       |
EOF

info "created ${dir#$ROOT/} (crate $crate)"
