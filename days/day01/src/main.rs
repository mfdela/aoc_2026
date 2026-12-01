//! Advent of Code 2026 - Day 1
//! https://adventofcode.com/2026/day/1

use std::cmp::Reverse;
use std::collections::BTreeMap;

/// Count how many times each number appears.
///
/// `BTreeMap` rather than `HashMap`: it keeps the keys sorted by value, which
/// makes the tie-breaks below deterministic.
fn frequencies(input: &str) -> BTreeMap<i64, usize> {
    let mut counts = BTreeMap::new();
    for n in aoc::parse_all::<i64>(input) {
        *counts.entry(n).or_insert(0) += 1;
    }
    counts
}

/// The `n` most common numbers, most frequent first.
///
/// Equal counts are broken by the larger number first, so the answer never
/// depends on iteration order.
fn most_common(counts: &BTreeMap<i64, usize>, n: usize) -> Vec<(i64, usize)> {
    let mut by_freq: Vec<(i64, usize)> = counts.iter().map(|(&v, &c)| (v, c)).collect();
    by_freq.sort_unstable_by_key(|&(value, count)| (Reverse(count), Reverse(value)));
    by_freq.truncate(n);
    by_freq
}

/// The `n` least common numbers, least frequent first.
///
/// Only the count ordering flips versus `most_common`; the tie-break stays
/// "larger number first" so both parts resolve ties by the same rule.
fn least_common(counts: &BTreeMap<i64, usize>, n: usize) -> Vec<(i64, usize)> {
    let mut by_freq: Vec<(i64, usize)> = counts.iter().map(|(&v, &c)| (v, c)).collect();
    by_freq.sort_unstable_by_key(|&(value, count)| (count, Reverse(value)));
    by_freq.truncate(n);
    by_freq
}

/// Multiply the picked numbers together.
///
/// Accumulates in `i128`: three `i64` values multiply past `i64::MAX` easily,
/// and `i64` would wrap silently in release builds. Refuses to multiply a
/// short list rather than returning a quietly wrong product.
fn product(label: &str, picks: &[(i64, usize)], want: usize) -> i128 {
    assert!(
        picks.len() == want,
        "need at least {want} distinct numbers, found {}",
        picks.len()
    );

    let shown: Vec<String> = picks.iter().map(|(v, c)| format!("{v} (x{c})")).collect();
    eprintln!("  {label}: {}", shown.join(", "));

    picks.iter().map(|&(value, _)| i128::from(value)).product()
}

fn part1(input: &str) -> impl std::fmt::Display {
    let counts = frequencies(input);
    product("most common 3 ", &most_common(&counts, 3), 3)
}

fn part2(input: &str) -> impl std::fmt::Display {
    let counts = frequencies(input);
    product("least common 3", &least_common(&counts, 3), 3)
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
9
100
9
9
9
2
";

    #[test]
    fn counts_each_number() {
        let f = frequencies(EXAMPLE);
        assert_eq!(f[&9], 4);
        assert_eq!(f[&3], 3);
        assert_eq!(f[&7], 2);
        assert_eq!(f[&100], 2);
        assert_eq!(f[&2], 1);
        assert_eq!(f.len(), 5);
    }

    #[test]
    fn picks_three_most_common_in_order() {
        // 9 x4, 3 x3, then 100 and 7 both x2 -> 100 wins on the larger-value tie-break
        let top = most_common(&frequencies(EXAMPLE), 3);
        assert_eq!(top, vec![(9, 4), (3, 3), (100, 2)]);
    }

    #[test]
    fn picks_three_least_common_in_order() {
        // 2 x1, then 100 and 7 both x2 -> 100 first on the same tie-break
        let bottom = least_common(&frequencies(EXAMPLE), 3);
        assert_eq!(bottom, vec![(2, 1), (100, 2), (7, 2)]);
    }

    #[test]
    fn multiplies_the_three_most_common() {
        // 9 * 3 * 100
        assert_eq!(part1(EXAMPLE).to_string(), "2700");
    }

    #[test]
    fn multiplies_the_three_least_common() {
        // 2 * 100 * 7
        assert_eq!(part2(EXAMPLE).to_string(), "1400");
    }

    #[test]
    fn both_ends_agree_when_only_three_distinct_values_exist() {
        // with exactly 3 distinct numbers both parts cover the same set,
        // so the products must match regardless of ordering
        let input = "1\n1\n1\n2\n2\n3\n";
        assert_eq!(part1(input).to_string(), part2(input).to_string());
    }

    #[test]
    fn equal_counts_prefer_the_larger_number() {
        // every value appears once, so the tie-break alone decides
        let counts = frequencies("10\n20\n30\n40\n50\n");
        assert_eq!(most_common(&counts, 3), vec![(50, 1), (40, 1), (30, 1)]);
        assert_eq!(least_common(&counts, 3), vec![(50, 1), (40, 1), (30, 1)]);
    }

    #[test]
    fn handles_negatives_and_blank_lines() {
        let f = frequencies("\n-5\n4\n\n-5\n");
        assert_eq!(f[&-5], 2);
        assert_eq!(f[&4], 1);
        assert_eq!(f.len(), 2);
    }

    #[test]
    fn product_beyond_i64_does_not_wrap() {
        // 3e9 * 3e9 * 4e9 = 3.6e28, far past i64::MAX (~9.22e18)
        let input = "3000000000\n3000000000\n4000000000\n4000000000\n5000000000\n5000000000\n";
        assert_eq!(part1(input).to_string(), "60000000000000000000000000000");
    }

    #[test]
    #[should_panic(expected = "need at least 3 distinct numbers")]
    fn too_few_distinct_numbers_fails_loudly() {
        let _ = part1("5\n5\n6\n").to_string();
    }

    #[test]
    #[should_panic(expected = "need at least 3 distinct numbers")]
    fn part2_also_fails_loudly_on_too_few() {
        let _ = part2("5\n5\n6\n").to_string();
    }
}
