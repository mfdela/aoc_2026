//! Advent of Code 2026 - Day 11
//! https://adventofcode.com/2026/day/11

/// The item number the Elves are looking for: the North Pole hard copy of pi.
const PI_ITEM: i64 = 2026;

/// Which way an instruction's guard compares the accumulator to its threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cmp {
    Less,
    Greater,
}

/// `acc = acc + X`, or `acc = X - acc` -- the language's only two operations.
///
/// Both are affine in the accumulator with slope +-1, which is why no operand
/// can ever be folded away: `Reverse` flips the sign of everything before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    /// `acc = acc + X`
    Add(i64),
    /// `acc = X - acc`
    Reverse(i64),
}

/// One line of the logistics software: an operation and an optional guard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Instruction {
    op: Op,
    /// `None` for an unconditional instruction.
    guard: Option<(Cmp, i64)>,
}

impl Instruction {
    /// Whether this instruction runs at all, given the current accumulator.
    fn fires(&self, acc: i64) -> bool {
        match self.guard {
            None => true,
            Some((Cmp::Less, threshold)) => acc < threshold,
            Some((Cmp::Greater, threshold)) => acc > threshold,
        }
    }

    /// The accumulator after this instruction. A guard that does not hold
    /// leaves the accumulator exactly as it was.
    fn apply(&self, acc: i64) -> i64 {
        if !self.fires(acc) {
            return acc;
        }
        match self.op {
            Op::Add(x) => acc + x,
            Op::Reverse(x) => x - acc,
        }
    }
}

/// Parse the whole program, rejecting anything that is not one of the two
/// documented forms rather than skipping it -- a silently dropped instruction
/// is a plausible wrong answer, which costs more than a loud failure.
fn parse(input: &str) -> Vec<Instruction> {
    aoc::lines(input)
        .iter()
        .map(|line| {
            let (body, guard) = match line.split_once(" if acc ") {
                None => (*line, None),
                Some((body, cond)) => {
                    let (sym, threshold) = cond
                        .split_once(' ')
                        .unwrap_or_else(|| panic!("malformed condition in {line:?}"));
                    let cmp = match sym {
                        "<" => Cmp::Less,
                        ">" => Cmp::Greater,
                        _ => panic!("unknown comparison {sym:?} in {line:?}"),
                    };
                    (body, Some((cmp, number(threshold, line))))
                }
            };

            let rest = body
                .strip_prefix("acc = ")
                .unwrap_or_else(|| panic!("instruction must assign to acc: {line:?}"));
            let op = match rest.strip_prefix("acc + ") {
                Some(x) => Op::Add(number(x, line)),
                None => {
                    let x = rest
                        .strip_suffix(" - acc")
                        .unwrap_or_else(|| panic!("unknown instruction form: {line:?}"));
                    Op::Reverse(number(x, line))
                }
            };
            Instruction { op, guard }
        })
        .collect()
}

/// Operands reach ~7.8e13, far past `i32`, so every value is `i64`.
fn number(text: &str, line: &str) -> i64 {
    text.trim()
        .parse()
        .unwrap_or_else(|e| panic!("bad number {text:?} in {line:?}: {e}"))
}

/// Run the program top to bottom from a starting accumulator.
///
/// `item` is a parameter rather than a baked-in 2026 because it *is* the
/// question: the program is a function from item number to location ID.
fn locate(program: &[Instruction], item: i64) -> i64 {
    program.iter().fold(item, |acc, ins| ins.apply(acc))
}

/// A closed interval of accumulator values, `lo ..= hi`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Span {
    lo: i64,
    hi: i64,
}

impl Span {
    fn count(&self) -> u64 {
        debug_assert!(self.lo <= self.hi);
        (i128::from(self.hi) - i128::from(self.lo) + 1) as u64
    }
}

/// Sort, drop empties, and fuse overlapping *or touching* spans, so a set of
/// accumulator values always has exactly one representation. Fusing `[1,3]`
/// with `[4,9]` matters: the counting at the end would otherwise be right
/// while every "is this canonical?" assertion was wrong.
fn canonical(spans: &mut Vec<Span>) {
    spans.retain(|s| s.lo <= s.hi);
    spans.sort_unstable();
    let mut out: Vec<Span> = Vec::with_capacity(spans.len());
    for &s in spans.iter() {
        match out.last_mut() {
            Some(prev) if s.lo <= prev.hi.saturating_add(1) => prev.hi = prev.hi.max(s.hi),
            _ => out.push(s),
        }
    }
    *spans = out;
}

/// The part of `spans` lying inside `lo ..= hi`.
fn clip(spans: &[Span], lo: i64, hi: i64) -> Vec<Span> {
    spans
        .iter()
        .map(|s| Span {
            lo: s.lo.max(lo),
            hi: s.hi.min(hi),
        })
        .filter(|s| s.lo <= s.hi)
        .collect()
}

impl Instruction {
    /// The accumulator values this instruction's guard lets through, and those
    /// it does not -- the two halves partition the integers.
    fn guard_regions(&self) -> (Span, Option<Span>) {
        const ALL: Span = Span {
            lo: i64::MIN,
            hi: i64::MAX,
        };
        match self.guard {
            None => (ALL, None),
            Some((Cmp::Less, t)) => (
                Span {
                    lo: i64::MIN,
                    hi: t.saturating_sub(1),
                },
                Some(Span {
                    lo: t,
                    hi: i64::MAX,
                }),
            ),
            Some((Cmp::Greater, t)) => (
                Span {
                    lo: t.saturating_add(1),
                    hi: i64::MAX,
                },
                Some(Span {
                    lo: i64::MIN,
                    hi: t,
                }),
            ),
        }
    }

    /// Pull a set of post-instruction values back to the set of
    /// pre-instruction values that reach it:
    ///
    /// ```text
    ///   pre(S) = ( op^-1(S) inside the guard ) union ( S outside the guard )
    ///              \___ instruction fired ___/        \___ it was skipped __/
    /// ```
    ///
    /// Both operations are isometries -- `Add` translates, `Reverse` reflects --
    /// so a set of spans pulls back to a set of spans, and a bounded set stays
    /// bounded. That is what keeps this finite.
    fn pull_back(&self, set: &[Span]) -> Vec<Span> {
        let inverted: Vec<Span> = set
            .iter()
            .map(|s| match self.op {
                // v = a + x  =>  a = v - x
                Op::Add(x) => Span {
                    lo: s.lo - x,
                    hi: s.hi - x,
                },
                // v = x - a  =>  a = x - v, which flips the span end for end
                Op::Reverse(x) => Span {
                    lo: x - s.hi,
                    hi: x - s.lo,
                },
            })
            .collect();

        let (fires, skips) = self.guard_regions();
        let mut out = clip(&inverted, fires.lo, fires.hi);
        if let Some(skips) = skips {
            out.extend(clip(set, skips.lo, skips.hi));
        }
        canonical(&mut out);
        out
    }
}

/// Every starting accumulator `x` with `locate(program, x) == target`.
///
/// Walking the program backwards from the single value `target`, rather than
/// forwards over all candidates. Forwards is hopeless: the program's domain
/// would have to be partitioned up front, and each guard can cut every
/// existing piece, so the piece count runs away long before the last
/// instruction. Backwards starts from one point and each step adds at most one
/// boundary per span, which stays tractable (62k spans on the real input).
fn preimage(program: &[Instruction], target: i64) -> Vec<Span> {
    let mut set = vec![Span {
        lo: target,
        hi: target,
    }];
    for ins in program.iter().rev() {
        set = ins.pull_back(&set);
    }
    set
}

/// Whether a set of spans is finite, i.e. neither end runs to infinity.
fn is_bounded(set: &[Span]) -> bool {
    match (set.first(), set.last()) {
        (Some(first), Some(last)) => first.lo > i64::MIN && last.hi < i64::MAX,
        _ => true, // the empty set is finite
    }
}

/// How many starting accumulators land on `target`.
fn count_sources(program: &[Instruction], target: i64) -> u64 {
    let set = preimage(program, target);
    // Unreachable by construction: every piece of the program has slope +-1, so
    // each contributes at most one solution and the preimage is always finite.
    // Kept as a guard against a bug in `pull_back` letting an unbounded span
    // through, which would otherwise be reported as a plausible huge count.
    assert!(
        is_bounded(&set),
        "preimage is unbounded, so no finite count exists"
    );
    set.iter().map(Span::count).sum()
}

fn part1(input: &str) -> impl std::fmt::Display {
    locate(&parse(input), PI_ITEM)
}

fn part2(input: &str) -> impl std::fmt::Display {
    count_sources(&parse(input), PI_ITEM)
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
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    fn real_input() -> String {
        aoc::input!()
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE).to_string(), "3545");
    }

    #[test]
    fn the_two_operations_match_the_worked_statements() {
        // "if the accumulator contains 11, acc = acc + -3 would change the
        //  accumulator to 8. After that, acc = 93 - acc would change it to 85."
        let program = parse("acc = acc + -3\nacc = 93 - acc");
        assert_eq!(locate(&program[..1], 11), 8);
        assert_eq!(locate(&program, 11), 85);
    }

    #[test]
    fn a_guard_that_fails_leaves_the_accumulator_untouched() {
        // "if the accumulator starts with 90, acc = acc + 10 if acc < 100 would
        //  change it to 100. Run a second time, it would do nothing."
        let program = parse("acc = acc + 10 if acc < 100");
        assert_eq!(locate(&program, 90), 100);
        assert_eq!(locate(&program, 100), 100, "100 < 100 is false");
        // Both comparisons are strict, so the threshold itself never fires.
        assert_eq!(locate(&parse("acc = acc + 10 if acc > 100"), 100), 100);
        assert_eq!(locate(&parse("acc = acc + 10 if acc > 100"), 101), 111);
    }

    #[test]
    fn parsing_keeps_both_forms_and_both_comparisons() {
        let program = parse(
            "acc = acc + 7\n\
             acc = 7 - acc\n\
             acc = acc + -7 if acc < -3\n\
             acc = -7 - acc if acc > 3",
        );
        assert_eq!(
            program,
            [
                Instruction {
                    op: Op::Add(7),
                    guard: None
                },
                Instruction {
                    op: Op::Reverse(7),
                    guard: None
                },
                Instruction {
                    op: Op::Add(-7),
                    guard: Some((Cmp::Less, -3))
                },
                Instruction {
                    op: Op::Reverse(-7),
                    guard: Some((Cmp::Greater, 3))
                },
            ]
        );
    }

    #[test]
    fn negative_operands_and_thresholds_survive_parsing() {
        // Every number in the real input may be negative, including thresholds.
        let program = parse("acc = -77955891266874 - acc if acc < -64814128665807");
        assert_eq!(
            program[0],
            Instruction {
                op: Op::Reverse(-77_955_891_266_874),
                guard: Some((Cmp::Less, -64_814_128_665_807)),
            }
        );
    }

    #[test]
    #[should_panic(expected = "unknown instruction form")]
    fn an_unknown_instruction_form_is_rejected() {
        parse("acc = acc * 3");
    }

    #[test]
    #[should_panic(expected = "instruction must assign to acc")]
    fn an_instruction_that_does_not_assign_to_acc_is_rejected() {
        parse("reg = acc + 3");
    }

    #[test]
    #[should_panic(expected = "unknown comparison")]
    fn an_unknown_comparison_is_rejected() {
        parse("acc = acc + 3 if acc == 3");
    }

    #[test]
    fn the_real_program_parses_whole_and_needs_more_than_32_bits() {
        let program = parse(&real_input());
        assert_eq!(program.len(), 174, "every line must parse");
        let widest = program
            .iter()
            .map(|ins| match ins.op {
                Op::Add(x) | Op::Reverse(x) => x.abs(),
            })
            .max()
            .expect("program is not empty");
        assert!(
            widest > i64::from(i32::MAX),
            "operands reach {widest}, so i32 would overflow"
        );
        // Both forms and both comparisons really do occur, so every arm of the
        // interpreter is exercised by the real input and not just the example.
        assert!(program.iter().any(|i| matches!(i.op, Op::Add(_))));
        assert!(program.iter().any(|i| matches!(i.op, Op::Reverse(_))));
        assert!(program.iter().any(|i| i.guard.is_none()));
        assert!(program
            .iter()
            .any(|i| matches!(i.guard, Some((Cmp::Less, _)))));
        assert!(program
            .iter()
            .any(|i| matches!(i.guard, Some((Cmp::Greater, _)))));
    }

    #[test]
    fn stepping_by_hand_agrees_with_the_fold() {
        // An independent derivation of the same answer: an explicit loop
        // rather than `fold`, and guards resolved through `Ordering` rather
        // than the `<` / `>` operators the interpreter uses.
        use std::cmp::Ordering;
        let program = parse(&real_input());
        let mut acc = PI_ITEM;
        for ins in &program {
            let fires = match ins.guard {
                None => true,
                Some((Cmp::Less, t)) => acc.cmp(&t) == Ordering::Less,
                Some((Cmp::Greater, t)) => acc.cmp(&t) == Ordering::Greater,
            };
            if fires {
                acc = match ins.op {
                    Op::Add(x) => acc + x,
                    Op::Reverse(x) => x - acc,
                };
            }
        }
        assert_eq!(acc.to_string(), part1(&real_input()).to_string());
    }

    #[test]
    fn every_instruction_is_affine_in_the_accumulator_with_slope_one() {
        // `Add` shifts, `Reverse` reflects: f(x+1) - f(x) is +1 or -1 whenever
        // the guard holds for both. This is the property part 2 leans on: both
        // operations are isometries, so pulling a span back yields a span.
        for ins in parse(&real_input()) {
            for x in [-1_000_000i64, 0, 2026, 1_000_000] {
                if ins.fires(x) && ins.fires(x + 1) {
                    assert_eq!(
                        (ins.apply(x + 1) - ins.apply(x)).abs(),
                        1,
                        "{ins:?} is not a slope +-1 map at {x}"
                    );
                }
            }
        }
    }

    // ---- part 2 ------------------------------------------------------------

    /// Deterministic sampling: a seeded LCG, so a failure is reproducible.
    struct Lcg(u64);

    impl Lcg {
        fn next_u64(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            self.0 >> 11
        }

        fn in_span(&mut self, s: Span) -> i64 {
            let width = (i128::from(s.hi) - i128::from(s.lo) + 1) as u128;
            (i128::from(s.lo) + (u128::from(self.next_u64()) % width) as i128) as i64
        }
    }

    fn expand(set: &[Span]) -> Vec<i64> {
        set.iter().flat_map(|s| s.lo..=s.hi).collect()
    }

    fn assert_canonical(set: &[Span], what: &str) {
        for s in set {
            assert!(s.lo <= s.hi, "{what}: empty span {s:?}");
        }
        for w in set.windows(2) {
            assert!(
                w[0].hi < w[1].lo,
                "{what}: {:?} and {:?} are unsorted or overlapping",
                w[0],
                w[1]
            );
            assert!(
                w[0].hi.saturating_add(1) < w[1].lo,
                "{what}: {:?} and {:?} touch and should have been fused",
                w[0],
                w[1]
            );
        }
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE).to_string(), "40");
    }

    #[test]
    fn example_part2_finds_exactly_the_published_location_ids() {
        // The statement lists all 40 of them, so pin the identities and not
        // merely the count -- a wrong set of the right size would pass above.
        let expected = [
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
            455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
            496, 497, 498, 503, 504, 507,
        ];
        let program = parse(EXAMPLE);
        let set = preimage(&program, PI_ITEM);
        assert_canonical(&set, "example preimage");
        assert_eq!(expand(&set), expected);
        for id in expected {
            assert_eq!(locate(&program, id), PI_ITEM, "id {id} must produce 2026");
        }
    }

    #[test]
    fn pulling_back_one_unguarded_instruction_inverts_it() {
        // acc = acc + 5 reaches 100 from 95 alone; acc = 30 - acc from -70.
        let add = parse("acc = acc + 5");
        assert_eq!(preimage(&add, 100), [Span { lo: 95, hi: 95 }]);
        let rev = parse("acc = 30 - acc");
        assert_eq!(preimage(&rev, 100), [Span { lo: -70, hi: -70 }]);
        // Reflecting about the same point twice is the *identity*, so the
        // preimage of 100 is exactly {100} -- composing two reflections must
        // not smear it into a range.
        let twice = parse("acc = 30 - acc\nacc = 30 - acc");
        assert_eq!(preimage(&twice, 100), [Span { lo: 100, hi: 100 }]);
        for x in [-50i64, 0, 100] {
            assert_eq!(locate(&twice, x), x, "two reflections are the identity");
        }
    }

    #[test]
    fn a_preimage_is_always_finite() {
        // Every piece of the program has slope +-1, so each contributes at most
        // one solution, and there are finitely many pieces: no target can have
        // an unbounded preimage. The bound check inside `count_sources` therefore
        // guards against a bug in `pull_back`, not against a legitimate input --
        // which is why there is no test that trips it.
        let program = parse(&real_input());
        let mut rng = Lcg(0x2026_4444);
        for _ in 0..12 {
            let target = rng.in_span(Span {
                lo: -1_000_000_000_000,
                hi: 1_000_000_000_000,
            });
            let set = preimage(&program, target);
            assert_canonical(&set, "random target");
            assert!(is_bounded(&set), "preimage of {target} is unbounded");
            count_sources(&program, target); // must not trip the bound assert
        }
    }

    #[test]
    fn a_guarded_instruction_pulls_back_through_both_branches() {
        // acc = acc + 5 if acc < 10
        //   fired:   a + 5 = 12 -> a = 7, and 7 < 10 holds         -> 7
        //   skipped: a = 12, and 12 < 10 is false, so it stands    -> 12
        let program = parse("acc = acc + 5 if acc < 10");
        assert_eq!(
            preimage(&program, 12),
            [Span { lo: 7, hi: 7 }, Span { lo: 12, hi: 12 }]
        );
        // Target 7: fired needs a = 2 (2 < 10, valid). Skipped needs a = 7,
        // but 7 < 10 holds so the instruction would have fired -- rejected.
        assert_eq!(preimage(&program, 7), [Span { lo: 2, hi: 2 }]);
        // Target 20: skipped branch only, since a = 15 would have fired.
        assert_eq!(preimage(&program, 20), [Span { lo: 20, hi: 20 }]);

        // The mirror case. This guard maps (-inf,10] to itself and [11,inf) to
        // [16,inf), so 11..=15 are unreachable -- the same kind of gap that
        // makes part 2's answer smaller than the span it covers.
        let program = parse("acc = acc + 5 if acc > 10");
        assert_eq!(preimage(&program, 20), [Span { lo: 15, hi: 15 }]);
        assert_eq!(preimage(&program, 10), [Span { lo: 10, hi: 10 }]);
        for unreachable in 11..=15 {
            assert!(
                preimage(&program, unreachable).is_empty(),
                "{unreachable} must be unreachable"
            );
        }
    }

    #[test]
    fn an_unreachable_target_has_an_empty_preimage() {
        // acc = acc + 2 if acc > 0 maps (-inf,0] to itself and [1,inf) to
        // [3,inf), so nothing lands on 1 or 2.
        let program = parse("acc = acc + 2 if acc > 0");
        for target in [1, 2] {
            assert!(
                preimage(&program, target).is_empty(),
                "{target} must be unreachable"
            );
            assert_eq!(count_sources(&program, target), 0);
        }
        for target in [0, 3, 4] {
            assert!(!preimage(&program, target).is_empty());
        }
    }

    #[test]
    fn canonical_fuses_touching_and_overlapping_spans() {
        let mut spans = vec![
            Span { lo: 10, hi: 12 },
            Span { lo: 4, hi: 9 },   // touches [10,12]
            Span { lo: 1, hi: 2 },   // leaves a gap at 3
            Span { lo: 5, hi: 6 },   // wholly inside [4,9]
            Span { lo: 20, hi: 19 }, // empty, must be dropped
        ];
        canonical(&mut spans);
        assert_eq!(spans, [Span { lo: 1, hi: 2 }, Span { lo: 4, hi: 12 }]);
        assert_canonical(&spans, "fused");
    }

    #[test]
    fn the_real_preimage_is_canonical_and_bounded() {
        let set = preimage(&parse(&real_input()), PI_ITEM);
        assert_canonical(&set, "real preimage");
        assert!(is_bounded(&set), "the real preimage must be finite");
        assert!(!set.is_empty(), "2026 must be reachable");
    }

    #[test]
    fn sampled_members_of_the_real_preimage_all_produce_2026() {
        let program = parse(&real_input());
        let set = preimage(&program, PI_ITEM);
        let mut rng = Lcg(0x2026_1111);
        for _ in 0..2000 {
            let s = set[rng.next_u64() as usize % set.len()];
            let id = rng.in_span(s);
            assert_eq!(locate(&program, id), PI_ITEM, "id {id} from {s:?}");
        }
    }

    #[test]
    fn sampled_non_members_of_the_real_preimage_never_produce_2026() {
        // The other half of the claim: no location ID is missing from the set.
        let program = parse(&real_input());
        let set = preimage(&program, PI_ITEM);
        let gaps: Vec<Span> = set
            .windows(2)
            .map(|w| Span {
                lo: w[0].hi + 1,
                hi: w[1].lo - 1,
            })
            .filter(|s| s.lo <= s.hi)
            .collect();
        assert!(!gaps.is_empty(), "the set must not be one solid block");
        let mut rng = Lcg(0x2026_2222);
        for _ in 0..2000 {
            let g = gaps[rng.next_u64() as usize % gaps.len()];
            let id = rng.in_span(g);
            assert_ne!(locate(&program, id), PI_ITEM, "id {id} in gap {g:?}");
        }
    }

    #[test]
    fn membership_is_exact_at_the_span_boundaries() {
        // Gaps run to millions wide, so exhaustive sweeps are impossible and
        // an off-by-one at an edge is the realistic failure. Check every
        // integer either side of a sample of edges instead.
        let program = parse(&real_input());
        let set = preimage(&program, PI_ITEM);
        let mut rng = Lcg(0x2026_3333);
        for _ in 0..40 {
            let s = set[rng.next_u64() as usize % set.len()];
            for edge in [s.lo, s.hi] {
                for id in edge - 3..=edge + 3 {
                    let member = set.binary_search_by(|p| {
                        if id < p.lo {
                            std::cmp::Ordering::Greater
                        } else if id > p.hi {
                            std::cmp::Ordering::Less
                        } else {
                            std::cmp::Ordering::Equal
                        }
                    });
                    assert_eq!(
                        member.is_ok(),
                        locate(&program, id) == PI_ITEM,
                        "id {id} near edge {edge} is classified wrongly"
                    );
                }
            }
        }
    }

    #[test]
    fn part1s_answer_round_trips_through_the_part2_machinery() {
        // 2026 is itself a location ID for the item number part 1 computed, so
        // it must appear in that target's preimage. Ties the two parts
        // together without hardcoding either answer.
        let program = parse(&real_input());
        let location = locate(&program, PI_ITEM);
        let set = preimage(&program, location);
        assert!(
            set.iter().any(|s| s.lo <= PI_ITEM && PI_ITEM <= s.hi),
            "2026 must be in the preimage of {location}"
        );
    }

    #[test]
    fn the_part2_count_exceeds_32_bits() {
        let answer: u64 = part2(&real_input()).to_string().parse().expect("a number");
        assert!(
            answer > u64::from(u32::MAX),
            "{answer} fits in 32 bits, so the u64 count is untested"
        );
    }

    #[test]
    fn the_count_equals_the_summed_span_widths() {
        // An independent tally: expand the arithmetic by hand with i128 rather
        // than trusting Span::count and the u64 sum.
        let set = preimage(&parse(&real_input()), PI_ITEM);
        let by_hand: i128 = set
            .iter()
            .map(|s| i128::from(s.hi) - i128::from(s.lo) + 1)
            .sum();
        assert_eq!(by_hand.to_string(), part2(&real_input()).to_string());
    }
}
