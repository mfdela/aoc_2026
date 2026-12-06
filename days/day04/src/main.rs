//! Advent of Code 2026 - Day 4
//! https://adventofcode.com/2026/day/4

/// Illegible position in a barcode: constrains nothing.
const UNKNOWN: u8 = b'?';
/// red, orange, yellow, green, blue, violet.
const COLORS: &[u8; 6] = b"roygbv";

/// Barcodes, one per line, validated to hold only colors and `?`.
fn parse(input: &str) -> Vec<&[u8]> {
    let rows = aoc::lines(input);
    assert!(!rows.is_empty(), "no barcodes");
    for row in &rows {
        assert!(!row.is_empty(), "empty barcode");
        for b in row.bytes() {
            assert!(
                b == UNKNOWN || COLORS.contains(&b),
                "unknown barcode character {:?}",
                b as char
            );
        }
    }
    rows.into_iter().map(str::as_bytes).collect()
}

/// Whether the printer can satisfy slot `r` of a `p`-instruction program.
///
/// The printer emits `t[i % p]` at position `i`, so every position in the
/// residue class `i % p == r` is printed from that one slot and they cannot
/// differ. `?` demands nothing, so the slot is satisfiable exactly when the
/// known colors in its class are all the same one — many known positions are
/// fine as long as they agree.
#[inline]
fn slot_consistent(barcode: &[u8], r: usize, p: usize) -> bool {
    let mut known = barcode[r..].iter().step_by(p).filter(|&&b| b != UNKNOWN);
    match known.next() {
        None => true, // class is entirely illegible: pick any color
        Some(&first) => known.all(|&b| b == first),
    }
}

/// Fewest printer instructions that can reproduce `barcode`.
///
/// Scanned upwards because validity is *not* monotone in `p` — a conflict at
/// distance `d` rules out only the divisors of `d`, so `p` can work while
/// `p + 1` fails, and there is nothing to binary search. `p == len` always
/// works (print the barcode itself), so the scan always terminates.
///
/// Note that KMP/Z borders cannot be used here: `?` matching makes equality
/// non-transitive (`r ~ ? ~ o` but `r != o`), which silently breaks the
/// failure-function argument. O(len^2) per barcode.
fn min_instructions(barcode: &[u8]) -> usize {
    let n = barcode.len();
    (1..=n)
        .find(|&p| (0..p).all(|r| slot_consistent(barcode, r, p)))
        .expect("p == len is always valid")
}

fn part1(input: &str) -> impl std::fmt::Display {
    parse(input)
        .iter()
        .map(|b| min_instructions(b) as u64)
        .sum::<u64>()
}

/// The newlines were noise: the whole document is a single barcode.
fn part2(input: &str) -> impl std::fmt::Display {
    min_instructions(&parse(input).concat())
}

fn main() {
    let input = aoc::input!();
    let t = std::time::Instant::now();
    let p1 = part1(&input);
    let t1 = t.elapsed();
    let p2 = part2(&input);
    let t2 = t.elapsed() - t1;
    println!("part 1: {p1}");
    println!("part 2: {p2}");
    eprintln!(
        "(part 1 {t1:.2?}, part 2 {t2:.2?}, total {:.2?})",
        t.elapsed()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    /// Part two's example document: the newlines are noise and the whole thing
    /// is one 70-character barcode, needing 16 instructions.
    const EXAMPLE_DOC: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    fn min_of(barcode: &str) -> usize {
        min_instructions(barcode.as_bytes())
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE).to_string(), "16");
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE_DOC).to_string(), "16");
        // The same characters as one pre-joined line must cost the same.
        let joined: String = EXAMPLE_DOC.lines().collect();
        assert_eq!(joined.len(), 70);
        assert_eq!(min_of(&joined), 16);
    }

    #[test]
    fn part2_ignores_where_the_line_breaks_fall() {
        // Rewrapping the document cannot change the answer, because part 2
        // throws the newlines away before doing anything else.
        let joined: String = EXAMPLE_DOC.lines().collect();
        for width in [1, 2, 3, 7, 23, 69, 70] {
            let rewrapped: String = joined
                .as_bytes()
                .chunks(width)
                .map(|c| std::str::from_utf8(c).unwrap())
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(
                part2(&rewrapped).to_string(),
                "16",
                "rewrapped at width {width}"
            );
        }
    }

    #[test]
    fn part2_of_a_single_line_is_just_that_lines_cost() {
        for barcode in ["rgbrgbrgbr", "o??v???y", "???", "r??????o"] {
            assert_eq!(
                part2(barcode).to_string(),
                min_of(barcode).to_string(),
                "{barcode}"
            );
        }
    }

    #[test]
    fn example_barcodes_individually() {
        // The per-line costs the puzzle walks through, so a wrong total points
        // at a specific barcode rather than just a wrong sum.
        assert_eq!(min_of("rgbrgbrgbr"), 3, "rgb repeated, then truncated");
        assert_eq!(min_of("?rv"), 2, "vr prints vrv");
        assert_eq!(min_of("o??v???y"), 5, "e.g. ovyvo prints ovyvoovy");
        assert_eq!(min_of("??bg?v??"), 4, "e.g. bvbg prints bvbgbvbg");
        assert_eq!(min_of("??b?????"), 1, "b prints bbbbbbbb");
        assert_eq!(min_of("???"), 1, "fully illegible: any single color");
    }

    #[test]
    fn illegible_positions_constrain_nothing() {
        assert_eq!(min_of("?"), 1);
        assert_eq!(min_of("????????"), 1);
        assert_eq!(min_of("r"), 1);
        assert_eq!(min_of("?????r??"), 1, "one known color anywhere costs 1");
    }

    #[test]
    fn a_class_may_hold_many_known_positions_if_they_agree() {
        // The rule is "at most one *distinct* color per class", not "at most
        // one known position": slot 0 here takes four agreeing demands.
        assert_eq!(min_of("rrrrrrrr"), 1);
        assert_eq!(min_of("rgrgrgrg"), 2);
        assert_eq!(min_of("r?r?r?r?"), 1, "the ?s may all be r too");
    }

    #[test]
    fn distant_conflicts_are_cheap() {
        // A conflict at distance d rules out only the divisors of d, so a
        // single far-apart pair of colors barely costs anything.
        assert_eq!(min_of("ro"), 2, "distance 1 rules out p=1");
        assert_eq!(min_of("r??o"), 2, "distance 3 rules out p=1,3 only");
        assert_eq!(min_of("r??????o"), 2, "distance 7 rules out p=1,7 only");
        assert_eq!(min_of("r?o"), 3, "distance 2 rules out p=1,2");
    }

    #[test]
    fn fully_legible_aperiodic_barcodes_cost_their_length() {
        assert_eq!(min_of("ro"), 2);
        assert_eq!(min_of("rog"), 3);
        assert_eq!(min_of("rogy"), 4);
        assert_eq!(min_of("rogybv"), 6);
    }

    #[test]
    #[should_panic(expected = "unknown barcode character")]
    fn rejects_unknown_colors() {
        part1("rgb\nrxb\n").to_string();
    }

    #[test]
    #[should_panic(expected = "no barcodes")]
    fn rejects_empty_input() {
        part1("").to_string();
    }

    /// Reference implementation: try every program of every length and keep the
    /// first that prints something matching the barcode. Exponential, so only
    /// usable on tiny inputs, but it assumes nothing about periodicity.
    ///
    /// Two colors suffice: a barcode over `{r, o, ?}` never needs a third, and
    /// free slots can take any color without changing the program's length.
    fn brute_force_min(barcode: &[u8]) -> usize {
        let n = barcode.len();
        for p in 1..=n {
            for mask in 0u32..(1 << p) {
                let prints_it = barcode.iter().enumerate().all(|(i, &b)| {
                    let slot = if (mask >> (i % p)) & 1 == 0 {
                        b'r'
                    } else {
                        b'o'
                    };
                    b == UNKNOWN || b == slot
                });
                if prints_it {
                    return p;
                }
            }
        }
        n
    }

    #[test]
    fn matches_brute_force_on_every_short_barcode() {
        // Exhaustive over {r, o, ?}^len for len 1..=8: 9,840 barcodes, each
        // checked against the definition of the printer itself.
        let alphabet = [b'r', b'o', UNKNOWN];
        let mut checked = 0;
        let mut combos = 1usize; // alphabet.len() ^ len, grown incrementally
        for len in 1..=8usize {
            combos *= alphabet.len();
            let mut barcode = vec![0u8; len];
            for n in 0..combos {
                let mut k = n;
                for slot in barcode.iter_mut() {
                    *slot = alphabet[k % 3];
                    k /= 3;
                }
                assert_eq!(
                    min_instructions(&barcode),
                    brute_force_min(&barcode),
                    "disagreement on {:?}",
                    std::str::from_utf8(&barcode).unwrap()
                );
                checked += 1;
            }
        }
        assert_eq!(checked, 9840);
    }
}
