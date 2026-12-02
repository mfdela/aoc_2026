//! Advent of Code 2026 - Day 2
//! https://adventofcode.com/2026/day/2

/// Waypoint colours in track order; the pattern repeats every six waypoints.
const COLORS: &[u8; 6] = b"roygbv";

/// Index of a colour within the repeating pattern.
fn color_index(c: u8) -> usize {
    COLORS
        .iter()
        .position(|&x| x == c)
        .unwrap_or_else(|| panic!("unknown waypoint colour {:?}", c as char))
}

/// Total distance travelled by a program, starting on a red waypoint.
///
/// Each step goes to the *next* waypoint of the given colour, so a step to the
/// colour we're already on travels a full lap of 6, never 0.
fn distance(program: &str) -> u64 {
    let mut pos = 0; // index into COLORS; red
    let mut total: u64 = 0;
    for c in program.bytes().filter(|b| !b.is_ascii_whitespace()) {
        let target = color_index(c);
        let step = (target + 6 - pos) % 6;
        // Steps are 1..=6; only the running total needs a wide type.
        total += if step == 0 { 6 } else { step as u64 };
        pos = target;
    }
    total
}

/// Rearrange the program greedily: at every move, use the remaining colour
/// that travels furthest from the current waypoint (same colour = 6, then the
/// colour just behind us = 5, ... down to the colour just ahead = 1).
///
/// Only the multiset of colours matters, so we track counts per colour.
fn greedy_order(program: &str) -> String {
    let mut counts = [0usize; 6];
    for c in program.bytes().filter(|b| !b.is_ascii_whitespace()) {
        counts[color_index(c)] += 1;
    }

    let total: usize = counts.iter().sum();
    let mut out = String::with_capacity(total);
    let mut pos = 0; // red
    for _ in 0..total {
        // Distance d lands on colour (pos + d) % 6; try the longest first.
        let target = (1..=6)
            .rev()
            .map(|d| (pos + d) % 6)
            .find(|&t| counts[t] > 0)
            .expect("a colour remains while moves remain");
        counts[target] -= 1;
        out.push(COLORS[target] as char);
        pos = target;
    }
    out
}

fn part1(input: &str) -> impl std::fmt::Display {
    distance(input)
}

fn part2(input: &str) -> impl std::fmt::Display {
    distance(&greedy_order(input))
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

    #[test]
    fn example_part1() {
        assert_eq!(part1("obbvb").to_string(), "16");
    }

    #[test]
    fn more_examples() {
        assert_eq!(distance("roygbv"), 11);
        assert_eq!(distance("vbgyor"), 30);
        assert_eq!(distance("vvvvvv"), 35);
    }

    #[test]
    fn same_colour_is_a_full_lap() {
        assert_eq!(distance("r"), 6);
        assert_eq!(distance(""), 0);
    }

    #[test]
    fn greedy_rearrangement_examples() {
        assert_eq!(greedy_order("rybryb"), "rrbbyy");
        assert_eq!(greedy_order("vrvbvg"), "rvvvbg");
        assert_eq!(part2("rybryb").to_string(), "32");
        assert_eq!(part2("vrvbvg").to_string(), "33");
        assert_eq!(part2("groovyyoyo").to_string(), "55");
        assert_eq!(part2("roygbvroygbvroygbv").to_string(), "103");
    }

    #[test]
    fn rearrangement_keeps_the_same_colours() {
        let mut a: Vec<u8> = "groovyyoyo".bytes().collect();
        let mut b: Vec<u8> = greedy_order("groovyyoyo").bytes().collect();
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a, b);
    }

    #[test]
    #[should_panic(expected = "unknown waypoint colour")]
    fn rejects_unknown_colours() {
        distance("rx");
    }
}
