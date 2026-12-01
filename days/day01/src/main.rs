//! Advent of Code 2026 - Day 1
//! https://adventofcode.com/2026/day/1

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Count how many times each number appears.
///
/// `BTreeMap` rather than `HashMap`: it keeps the keys sorted by value, so the
/// report is deterministic without a separate sort pass.
fn frequencies(input: &str) -> BTreeMap<i64, usize> {
    let mut counts = BTreeMap::new();
    for n in aoc::parse_all::<i64>(input) {
        *counts.entry(n).or_insert(0) += 1;
    }
    counts
}

fn part1(input: &str) -> impl std::fmt::Display {
    let counts = frequencies(input);
    let width = counts
        .keys()
        .map(|n| n.to_string().len())
        .max()
        .unwrap_or(0);

    let mut out = String::new();
    for (n, count) in &counts {
        let _ = write!(out, "\n  {n:>width$}: {count}");
    }
    let _ = write!(
        out,
        "\n  ({} distinct of {} values)",
        counts.len(),
        counts.values().sum::<usize>()
    );
    out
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

    const EXAMPLE: &str = "\
3
7
3
100
7
3
";

    #[test]
    fn counts_each_number() {
        let f = frequencies(EXAMPLE);
        assert_eq!(f[&3], 3);
        assert_eq!(f[&7], 2);
        assert_eq!(f[&100], 1);
        assert_eq!(f.len(), 3);
    }

    #[test]
    fn keys_are_sorted_numerically_not_lexically() {
        // "100" sorts before "3" as a string; as i64 it must come last.
        let keys: Vec<i64> = frequencies(EXAMPLE).into_keys().collect();
        assert_eq!(keys, vec![3, 7, 100]);
    }

    #[test]
    fn handles_negatives_and_blank_lines() {
        let f = frequencies("\n-5\n4\n\n-5\n");
        assert_eq!(f[&-5], 2);
        assert_eq!(f[&4], 1);
        assert_eq!(f.len(), 2);
    }

    #[test]
    fn empty_input_is_empty_not_a_panic() {
        assert!(frequencies("").is_empty());
    }

    #[test]
    fn report_is_aligned_and_totals() {
        assert_eq!(
            part1(EXAMPLE).to_string(),
            "\n    3: 3\n    7: 2\n  100: 1\n  (3 distinct of 6 values)"
        );
    }
}
