//! Advent of Code 2026 - Day 1
//! https://adventofcode.com/2026/day/1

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

    const EXAMPLE: &str = "\
";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE).to_string(), "todo");
    }
}
