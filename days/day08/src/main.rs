//! Advent of Code 2026 - Day 8
//! https://adventofcode.com/2026/day/8
//!
//! A seed string is extended step by step. On step `N` (counting from 1), take
//! the `N` letters starting at the `N`th letter, reverse them, and append:
//!
//!     step 3 of "abcdeacb":  abcdeacb
//!                              ^^^   vvv
//!                            abcdeacbedc
//!
//! Each step appends exactly `N` letters, so the length after step `N` is
//! `L0 + N(N+1)/2`. The password is a window of the extended string, given by a
//! 1-indexed start and a length.

/// The three parameters the puzzle hands over.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Spec<'a> {
    seed: &'a str,
    /// 1-indexed position of the password's first letter. `u64` because part 2
    /// shifts it to ~10^14, far past any string that could be built.
    start: u64,
    length: usize,
}

fn parse(input: &str) -> Spec<'_> {
    let lines = aoc::lines(input);
    assert_eq!(
        lines.len(),
        3,
        "expected 3 parameter lines, got {}",
        lines.len()
    );

    fn field<'a>(line: &'a str, label: &str) -> &'a str {
        let (key, value) = line
            .split_once(": ")
            .unwrap_or_else(|| panic!("{line:?} is not a 'Label: value' line"));
        assert_eq!(key, label, "expected a {label:?} line, got {key:?}");
        value.trim()
    }

    fn number<T: std::str::FromStr>(line: &str, label: &str) -> T
    where
        T::Err: std::fmt::Display,
    {
        let v = field(line, label);
        v.parse()
            .unwrap_or_else(|e| panic!("{label} {v:?} is not a number: {e}"))
    }

    let seed = field(lines[0], "Seed");
    assert!(
        !seed.is_empty() && seed.bytes().all(|b| b.is_ascii_lowercase()),
        "seed {seed:?} is not a non-empty run of lowercase letters"
    );
    let spec = Spec {
        seed,
        start: number(lines[1], "Password start"),
        length: number(lines[2], "Password length"),
    };
    assert!(spec.start >= 1, "the password start is 1-indexed");
    assert!(spec.length >= 1, "the password has no letters");
    spec
}

/// Extend `seed` by the step rule until it holds at least `min_len` letters.
///
/// `min_len` is a parameter rather than derived from the password, so the same
/// core serves "extend far enough to read the password" and any other bound.
fn extend(seed: &str, min_len: usize) -> Vec<u8> {
    let mut s: Vec<u8> = seed.bytes().collect();
    // Step N reads the window [N-1, 2N-2] of the string as it stands *before*
    // the step, so that window must already exist. Before step N the length is
    // L0 + N(N-1)/2, and the requirement L0 + N(N-1)/2 >= 2N-1 rearranges to
    // L0 >= 2N-1 - N(N-1)/2, whose right side peaks at 2 (at N=2 and N=3) and
    // goes negative from N=5 on. So every seed of 2+ letters is safe forever,
    // and only a 1-letter seed breaks the rule -- at step 2, which wants the
    // window [1,2] of a 2-letter string. Checked rather than assumed.
    for n in 1usize.. {
        if s.len() >= min_len {
            break;
        }
        let (lo, hi) = (n - 1, 2 * n - 2);
        assert!(
            hi < s.len(),
            "step {n} would copy letters it is appending: \
             window [{lo},{hi}] of a {}-letter string (seed {seed:?} is too short)",
            s.len()
        );
        // Reversed copy of s[lo..=hi]. Collected first because `s` is extended
        // in place and the source range must not see the new letters.
        let block: Vec<u8> = s[lo..=hi].iter().rev().copied().collect();
        s.extend_from_slice(&block);
    }
    s
}

/// The password: `length` letters from the extended seed, starting at the
/// 1-indexed position `start`.
///
/// Builds the string, so it needs `start + length` to be a sane size. Part 2's
/// start is not, and uses [`password_resolved`] instead.
fn password(spec: Spec<'_>) -> String {
    let from = usize::try_from(spec.start - 1).expect("password start too large to build");
    let to = from + spec.length;
    let s = extend(spec.seed, to);
    String::from_utf8(s[from..to].to_vec()).expect("the alphabet is ASCII letters")
}

// ---------------------------------------------------------------------------
// part 2: the same string, 10^14 letters in
//
// Part 2 shifts the start to ~10^14, so the string cannot be built -- it would
// take 100 TB. It does not need to be. Every letter is a copy of an earlier
// letter, so a position can be traced back to the seed:
//
//   step n appends n letters, so the blocks start at triangular numbers --
//   block n covers offsets [T(n-1), T(n)) past the seed, with T(k) = k(k+1)/2
//
//   the block is the reverse of s[n-1 ..= 2n-2], so offset `o` within it is a
//   copy of position 2n-2-o
//
// and 2n-2 is far below the position asked about, so each hop shrinks the
// problem roughly like a square root: ~10^14 -> ~10^7 -> ~10^4 -> ~350 -> ...
// The real input resolves every letter in at most 6 hops.
// ---------------------------------------------------------------------------

/// Part 2's addition to the password start.
const PART2_OFFSET: u64 = 100_000_000_000_000;

/// `T(k) = k(k+1)/2`, the total length appended by steps `1..=k`.
fn triangular(k: u64) -> u64 {
    // k reaches ~1.5e7 for part 2, so k*(k+1) stays well inside u64.
    k.checked_mul(k + 1).expect("step number overflowed") / 2
}

/// The step whose appended block contains offset `q`, counted past the seed.
///
/// Inverting `T(n-1) <= q < T(n)` gives `n = floor((1 + sqrt(1 + 8q)) / 2)`,
/// computed with integer sqrt and then corrected in both directions.
///
/// To be clear about why `isqrt` rather than `f64::sqrt`: at this puzzle's
/// scale a float would also be correct. `q` reaches ~10^14, so `1 + 8q` is
/// ~8*10^14, comfortably under `2^53` where an `f64` still holds every integer
/// exactly. The first wrong answer only appears past `q ~ 1.1e15` (`1 + 8q`
/// crossing `2^53`), and from 10^16 upward *every* triangular boundary comes
/// out one too high. `isqrt` is exact at every scale and costs nothing here,
/// so it needs no such argument -- and the two correction loops mean the
/// result is bracket-checked rather than trusted either way.
fn step_containing(q: u64) -> u64 {
    let disc = q
        .checked_mul(8)
        .and_then(|v| v.checked_add(1))
        .expect("offset too large");
    let mut n = ((1 + disc.isqrt()) / 2).max(1);
    while triangular(n - 1) > q {
        n -= 1;
    }
    while triangular(n) <= q {
        n += 1;
    }
    debug_assert!(triangular(n - 1) <= q && q < triangular(n));
    n
}

/// The letter at 0-indexed position `p`, without building the string.
fn letter_at(seed: &str, p: u64) -> u8 {
    let bytes = seed.as_bytes();
    let l0 = bytes.len() as u64;
    // A 1-letter seed does not merely overflow its window (as `extend`
    // reports) -- it makes this recursion stall: position 2 maps to itself,
    // because step 2's block is the reverse of s[1..=2], which contains
    // position 2. Every seed of 2+ letters strictly decreases.
    assert!(
        l0 >= 2,
        "seed {seed:?} is too short for the rule: a 1-letter seed maps position 2 to itself"
    );
    let mut p = p;
    let mut hops = 0u32;
    while p >= l0 {
        let q = p - l0;
        let n = step_containing(q);
        let off = q - triangular(n - 1);
        debug_assert!(off < n);
        let next = (2 * n - 2) - off;
        debug_assert!(next < p, "hop must shrink the position: {p} -> {next}");
        p = next;
        hops += 1;
        // Each hop is roughly a square root, so even u64::MAX needs well under
        // 64. A cap turns a hypothetical stall into a message instead of a hang.
        assert!(hops < 64, "position {p} failed to resolve in {hops} hops");
    }
    bytes[p as usize]
}

/// The password read by resolving each position individually.
fn password_resolved(spec: Spec<'_>) -> String {
    let from = spec.start - 1;
    (0..spec.length as u64)
        .map(|i| {
            let p = from.checked_add(i).expect("password position overflowed");
            letter_at(spec.seed, p) as char
        })
        .collect()
}

fn part1(input: &str) -> impl std::fmt::Display {
    password(parse(input))
}

fn part2(input: &str) -> impl std::fmt::Display {
    let spec = parse(input);
    let start = spec
        .start
        .checked_add(PART2_OFFSET)
        .expect("password start overflowed");
    password_resolved(Spec { start, ..spec })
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
Seed: abcde
Password start: 60
Password length: 8";

    /// Every step the puzzle prints, in order.
    const EXAMPLE_STEPS: [&str; 11] = [
        "abcdea",
        "abcdeacb",
        "abcdeacbedc",
        "abcdeacbedccaed",
        "abcdeacbedccaedebcae",
        "abcdeacbedccaedebcaecdebca",
        "abcdeacbedccaedebcaecdebcaaccdebc",
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb",
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde",
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd",
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc",
    ];

    fn as_str(bytes: &[u8]) -> &str {
        std::str::from_utf8(bytes).unwrap()
    }

    /// Resolve one position by *scanning* for the step, never inverting.
    ///
    /// Independent check on the shipped [`letter_at`], which inverts the
    /// triangular numbers with an integer sqrt. This one walks `n` upward one
    /// step at a time, so it shares no arithmetic with `step_containing` and
    /// cannot agree with it by sharing a bug. Far too slow for part 2's 10^14,
    /// which is exactly why the inversion exists.
    fn letter_at_scanning(seed: &str, p: u64) -> u8 {
        let l0 = seed.len() as u64;
        let mut p = p;
        while p >= l0 {
            // The block appended by step N covers [L0 + N(N-1)/2, L0 + N(N+1)/2).
            let mut n = 1;
            while l0 + n * (n + 1) / 2 <= p {
                n += 1;
            }
            let off = p - (l0 + n * (n - 1) / 2);
            assert!(off < n, "offset {off} outside step {n}'s block");
            p = (2 * n - 2) - off;
        }
        seed.as_bytes()[p as usize]
    }

    #[test]
    fn reproduces_every_published_step() {
        // Ask for one letter past each step's output, so extend stops there.
        for (i, want) in EXAMPLE_STEPS.iter().enumerate() {
            let got = extend("abcde", want.len());
            assert_eq!(
                as_str(&got),
                *want,
                "step {} (asked for {} letters)",
                i + 1,
                want.len()
            );
        }
    }

    #[test]
    fn each_step_appends_exactly_n_letters() {
        // L_N = L0 + N(N+1)/2, the closed form the step rule implies.
        let l0 = 5;
        for n in 1..=40usize {
            let target = l0 + n * (n + 1) / 2;
            let got = extend("abcde", target);
            assert_eq!(got.len(), target, "length after step {n}");
        }
    }

    #[test]
    fn extend_stops_as_soon_as_it_is_long_enough() {
        // Never overshoots by more than the final step's contribution, and
        // never grows when already long enough.
        assert_eq!(extend("abcde", 0).len(), 5);
        assert_eq!(extend("abcde", 5).len(), 5);
        assert_eq!(extend("abcde", 6).len(), 6);
        assert_eq!(extend("abcde", 7).len(), 8);
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE).to_string(), "dceacbed");
    }

    #[test]
    fn the_start_is_one_indexed() {
        let spec = Spec {
            seed: "abcde",
            start: 1,
            length: 5,
        };
        assert_eq!(password(spec), "abcde", "position 1 is the first letter");
        assert_eq!(
            password(Spec { length: 1, ..spec }),
            "a",
            "a one-letter password at the very start"
        );
        assert_eq!(
            password(Spec {
                start: 6,
                length: 1,
                ..spec
            }),
            "a",
            "step 1 copies the first letter to position 6"
        );
    }

    #[test]
    fn all_three_derivations_agree_on_every_position() {
        // Not just the password window -- every letter the simulator produces,
        // checked against both resolvers.
        for seed in ["abcde", "cdnbhrvq", "xyz", "qqqq", "ab"] {
            let built = extend(seed, 2_000);
            for (p, &byte) in built.iter().enumerate() {
                let p = p as u64;
                assert_eq!(
                    letter_at(seed, p),
                    byte,
                    "inverting resolver at position {p} of seed {seed:?}"
                );
                assert_eq!(
                    letter_at_scanning(seed, p),
                    byte,
                    "scanning resolver at position {p} of seed {seed:?}"
                );
            }
        }
    }

    // -----------------------------------------------------------------------
    // part 2: resolving positions far past any buildable string
    // -----------------------------------------------------------------------

    #[test]
    fn example_part2() {
        // The puzzle states the answer for start 100000000000060, length 8.
        assert_eq!(part2(EXAMPLE).to_string(), "edebcaac");
    }

    #[test]
    fn part2_shifts_the_start_by_the_stated_offset() {
        assert_eq!(PART2_OFFSET, 100_000_000_000_000);
        let spec = parse(EXAMPLE);
        let shifted = Spec {
            start: spec.start + PART2_OFFSET,
            ..spec
        };
        assert_eq!(shifted.start, 100_000_000_000_060);
        assert_eq!(password_resolved(shifted), "edebcaac");
    }

    #[test]
    fn step_containing_brackets_every_offset() {
        // T(n-1) <= q < T(n), checked exhaustively over the small offsets and
        // then precisely at every triangular boundary up to part 2's scale --
        // the boundaries are where an integer-sqrt off-by-one would hide.
        for q in 0..5_000u64 {
            let n = step_containing(q);
            assert!(n >= 1, "q={q} gave step 0");
            assert!(
                triangular(n - 1) <= q && q < triangular(n),
                "q={q} landed in step {n}: [{}, {})",
                triangular(n - 1),
                triangular(n)
            );
        }
        for n in 1..20_000_000u64 {
            if n > 2_000 && n % 9_973 != 0 {
                continue; // thin out the far range, keeping the small one dense
            }
            let (lo, hi) = (triangular(n - 1), triangular(n));
            assert_eq!(step_containing(lo), n, "first offset of step {n}");
            assert_eq!(step_containing(hi - 1), n, "last offset of step {n}");
        }
    }

    #[test]
    fn step_containing_matches_a_linear_scan() {
        // Independent of the sqrt inversion entirely.
        for q in 0..20_000u64 {
            let mut n = 1;
            while triangular(n) <= q {
                n += 1;
            }
            assert_eq!(step_containing(q), n, "q={q}");
        }
    }

    #[test]
    fn resolving_is_cheap_at_part2_scale() {
        // Each hop is roughly a square root, so the real input must resolve in
        // a handful. Pinned so a regression to linear scanning is visible.
        let seed = "cdnbhrvq";
        let mut worst = 0;
        for i in 0..64u64 {
            let p = PART2_OFFSET + 1_290 - 1 + i;
            let mut hops = 0;
            let mut q = p;
            while q >= seed.len() as u64 {
                let n = step_containing(q - seed.len() as u64);
                q = (2 * n - 2) - (q - seed.len() as u64 - triangular(n - 1));
                hops += 1;
            }
            worst = worst.max(hops);
        }
        assert!(
            worst <= 8,
            "resolution took {worst} hops, expected a handful"
        );
    }

    #[test]
    fn the_two_password_readers_agree_where_both_can_run() {
        // `password` builds the string, `password_resolved` does not. For any
        // start small enough to build, they must produce the same letters --
        // which is what licenses trusting the resolver alone at 10^14.
        for seed in ["abcde", "cdnbhrvq"] {
            for start in [1u64, 2, 5, 6, 7, 59, 60, 61, 500, 1_290, 2_500] {
                for length in [1usize, 8, 16] {
                    let spec = Spec {
                        seed,
                        start,
                        length,
                    };
                    assert_eq!(
                        password(spec),
                        password_resolved(spec),
                        "seed {seed:?} start {start} length {length}"
                    );
                }
            }
        }
    }

    #[test]
    #[should_panic(expected = "maps position 2 to itself")]
    fn the_resolver_rejects_a_one_letter_seed() {
        // Not merely out of range: position 2 maps to itself, so a resolver
        // without this guard spins forever instead of failing.
        let _ = letter_at("a", 2);
    }

    #[test]
    fn no_letter_outside_the_seed_ever_appears() {
        // Every step copies existing letters, so the alphabet cannot grow --
        // true at 10^14 as well, where only the resolver can check it.
        for seed in ["abcde", "cdnbhrvq", "mz"] {
            let seen: std::collections::BTreeSet<u8> = extend(seed, 1_000).into_iter().collect();
            let from_seed: std::collections::BTreeSet<u8> = seed.bytes().collect();
            assert!(
                seen.is_subset(&from_seed),
                "seed {seed:?} grew letters it did not start with"
            );
            for i in 0..256u64 {
                let b = letter_at(seed, PART2_OFFSET + i);
                assert!(
                    from_seed.contains(&b),
                    "seed {seed:?} produced {:?} at 10^14+{i}",
                    b as char
                );
            }
        }
    }

    #[test]
    #[should_panic(expected = "would copy letters it is appending")]
    fn rejects_a_one_letter_seed() {
        // Step 2 wants the window [1,2] of a 2-letter string.
        let _ = extend("a", 50);
    }

    #[test]
    fn a_two_letter_seed_is_the_shortest_that_works() {
        // The bound says 2 is enough and 1 is not. Check the boundary both
        // ways rather than trusting the algebra.
        let two = extend("ab", 200);
        assert_eq!(two.len(), 2 + 20 * 21 / 2, "L0=2 runs without tripping");
        assert!(two.len() >= 200);
        assert!(
            std::panic::catch_unwind(|| extend("a", 200)).is_err(),
            "a 1-letter seed must be rejected"
        );
    }

    #[test]
    #[should_panic(expected = "expected 3 parameter lines")]
    fn rejects_a_short_input() {
        let _ = parse("Seed: abcde\nPassword start: 60");
    }

    #[test]
    #[should_panic(expected = "expected a \"Seed\" line")]
    fn rejects_reordered_parameters() {
        let _ = parse("Password start: 60\nSeed: abcde\nPassword length: 8");
    }

    #[test]
    #[should_panic(expected = "is not a number")]
    fn rejects_a_non_numeric_parameter() {
        let _ = parse("Seed: abcde\nPassword start: sixty\nPassword length: 8");
    }

    #[test]
    #[should_panic(expected = "is not a non-empty run of lowercase letters")]
    fn rejects_a_non_letter_seed() {
        let _ = parse("Seed: ab3de\nPassword start: 60\nPassword length: 8");
    }

    #[test]
    #[should_panic(expected = "is not a 'Label: value' line")]
    fn rejects_a_line_without_a_label() {
        let _ = parse("Seed: abcde\n60\nPassword length: 8");
    }
}
