//! Advent of Code 2026 - Day 7
//! https://adventofcode.com/2026/day/7

use std::collections::HashMap;

/// A 2D location.
type Point = (i64, i64);

/// One way of pinning down a location.
///
/// Names are borrowed from the input rather than owned: the instructions are
/// a lookup table over the input text, not a structure that outlives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rule<'a> {
    /// `X is at 123,456`
    At(Point),
    /// `Y is -2,+8 from X`
    From(Point, &'a str),
    /// `Z is between X and Y`
    Between(&'a str, &'a str),
}

/// Every rule given for each named location.
///
/// A `Vec` per name, not one rule: the real input states 185 of its 775 rules
/// for a name that already has one, so inserting a single rule per name throws
/// away whichever duplicate loses, and that changes how much of the document
/// can be resolved at all.
type Document<'a> = HashMap<&'a str, Vec<Rule<'a>>>;

/// A signed offset component, which the input writes with an explicit sign.
///
/// `i64::from_str` accepts a leading `+`, so `+17`, `-161` and `-0` all parse
/// directly; this only rejects the empty string and stray characters.
fn offset(s: &str) -> i64 {
    s.parse()
        .unwrap_or_else(|_| panic!("not a signed number: {s:?}"))
}

/// `123,456` or `-2,+8`.
fn pair(s: &str) -> Point {
    let (x, y) = s
        .split_once(',')
        .unwrap_or_else(|| panic!("not a coordinate pair: {s:?}"));
    (offset(x), offset(y))
}

/// A location name.
fn name(s: &str) -> &str {
    assert!(
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_uppercase()),
        "not a location name: {s:?}"
    );
    s
}

/// The shovel instructions.
///
/// Every rule reads `NAME is <something>`, and because names are capitals only
/// the keywords `at`, `from`, `between` and `and` cannot collide with one.
fn parse(input: &str) -> Document<'_> {
    let mut doc: Document = HashMap::new();
    for line in aoc::lines(input) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (subject, rest) = line
            .split_once(" is ")
            .unwrap_or_else(|| panic!("rule has no ' is ': {line:?}"));

        let rule = if let Some(coords) = rest.strip_prefix("at ") {
            Rule::At(pair(coords))
        } else if let Some((lhs, anchor)) = rest.split_once(" from ") {
            Rule::From(pair(lhs), name(anchor))
        } else if let Some(ends) = rest.strip_prefix("between ") {
            let (a, b) = ends
                .split_once(" and ")
                .unwrap_or_else(|| panic!("'between' without ' and ': {line:?}"));
            Rule::Between(name(a), name(b))
        } else {
            panic!("unrecognised rule: {line:?}");
        };

        doc.entry(name(subject)).or_default().push(rule);
    }
    assert!(!doc.is_empty(), "no rules in the input");
    doc
}

/// Exact midpoint of two locations.
///
/// The puzzle says *exactly* halfway, so an odd sum would describe a location
/// that does not exist rather than one to round. No `between` rule reachable
/// in the real input has one.
fn midpoint(a: Point, b: Point) -> Point {
    let (sx, sy) = (a.0 + b.0, a.1 + b.1);
    assert!(
        sx % 2 == 0 && sy % 2 == 0,
        "{a:?} and {b:?} have no exact midpoint"
    );
    (sx / 2, sy / 2)
}

/// How deep the resolver will follow a chain of rules before refusing.
///
/// `locate` recurses, and a stack overflow aborts the process with no usable
/// message, so stop well short of one. Measured on the smallest stack this
/// runs on, a 2 MiB test thread in a debug build: frames are ~386 bytes and
/// the real cliff is near 5,450. This cap uses under 400 KiB, a 5x margin,
/// and is still 45x the longest chain in the real input, which is 22.
const MAX_DEPTH: usize = 1_000;

/// Where `target` is, or `None` if the document never pins it down.
///
/// Resolution has to be allowed to fail. 275 of the names the real input
/// mentions are never defined, leaving 62% of its locations unresolvable, and
/// the puzzle's own example includes `G is +0,-0 from H` with no `H` anywhere.
///
/// Follows the rules "as necessary" from `target` rather than resolving the
/// whole document: the shovel's dependencies are a quarter of the real input,
/// and the unresolvable majority is never visited.
fn locate(doc: &Document<'_>, target: &str) -> Option<Point> {
    fn go<'a>(
        doc: &Document<'a>,
        at: &'a str,
        open: &mut Vec<&'a str>,
        found: &mut HashMap<&'a str, Point>,
    ) -> Option<Point> {
        if let Some(&p) = found.get(at) {
            return Some(p);
        }
        // Look the rules up before marking the name open, so a name with no
        // rules at all cannot leave the open set unbalanced on the way out.
        let rules = doc.get(at)?;
        // A name already being resolved means its rules depend on themselves,
        // so this branch pins nothing down. Not cached: the failure is a
        // property of the current path, and the same name may resolve fine
        // via another rule elsewhere.
        if open.contains(&at) {
            return None;
        }
        // The open set *is* the current chain, so its length is the depth.
        assert!(
            open.len() < MAX_DEPTH,
            "chain of rules deeper than {MAX_DEPTH} at {at}"
        );

        open.push(at);
        let mut answer = None;
        for &rule in rules {
            answer = match rule {
                Rule::At(p) => Some(p),
                Rule::From(d, anchor) => {
                    go(doc, anchor, open, found).map(|p| (p.0 + d.0, p.1 + d.1))
                }
                Rule::Between(a, b) => go(doc, a, open, found)
                    .zip(go(doc, b, open, found))
                    .map(|(a, b)| midpoint(a, b)),
            };
            // First rule that works wins; the rest are redundant routes.
            if answer.is_some() {
                break;
            }
        }
        open.pop();

        // Only successes are cached, for the reason given above.
        if let Some(p) = answer {
            found.insert(at, p);
        }
        answer
    }

    // Re-borrow the name from the document, so a caller's query string does
    // not have to outlive the input text. A name with no rule is simply
    // unresolvable, which is the same answer the search would give.
    let (&key, _) = doc.get_key_value(target)?;
    go(doc, key, &mut Vec::new(), &mut HashMap::new())
}

// ---------------------------------------------------------------------------
// part 2: the rules as simultaneous equations
//
// Part 1 only ever pushes known values downhill, so it can resolve a name
// solely by evaluating that name's own rules. The X is not reachable that way:
// it is never defined, and appears exactly once, as a *reference* inside
// another location's rule. The input pins it down anyway, because two rules
// can describe the same point:
//
//     HFMTW is between RDJ and CM
//     HFMTW is between X and CM
//
// Subtracting one from the other cancels CM and leaves X = RDJ, even though
// neither HFMTW nor CM is ever resolvable. That is elimination between two
// rules, not evaluation of one, so part 2 reads every rule as a linear
// equation and solves the whole system exactly:
//
//     A is at p            ->   A         = p
//     A is d from B        ->   A - B     = d
//     A is between B and C ->  2A - B - C = 0
//
// Exact rational arithmetic, not floating point: a midpoint halves a
// coordinate, and the answer has to be an exact lattice point.
// ---------------------------------------------------------------------------

/// A rational number, always in lowest terms with a positive denominator.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Rat {
    num: i128,
    den: i128,
}

impl Rat {
    const ZERO: Rat = Rat { num: 0, den: 1 };

    fn new(num: i128, den: i128) -> Rat {
        assert!(den != 0, "rational with zero denominator");
        let sign = if den < 0 { -1 } else { 1 };
        let g = gcd(num.unsigned_abs(), den.unsigned_abs()) as i128;
        Rat {
            num: sign * num / g,
            den: sign * den / g,
        }
    }

    fn int(n: i64) -> Rat {
        Rat {
            num: n as i128,
            den: 1,
        }
    }

    fn is_zero(self) -> bool {
        self.num == 0
    }

    fn add(self, o: Rat) -> Rat {
        Rat::new(
            self.num
                .checked_mul(o.den)
                .and_then(|a| o.num.checked_mul(self.den).and_then(|b| a.checked_add(b)))
                .expect("rational overflow while adding"),
            self.den.checked_mul(o.den).expect("rational overflow"),
        )
    }

    fn sub(self, o: Rat) -> Rat {
        self.add(Rat {
            num: -o.num,
            den: o.den,
        })
    }

    fn mul(self, o: Rat) -> Rat {
        Rat::new(
            self.num.checked_mul(o.num).expect("rational overflow"),
            self.den.checked_mul(o.den).expect("rational overflow"),
        )
    }

    fn div(self, o: Rat) -> Rat {
        assert!(!o.is_zero(), "division by zero");
        self.mul(Rat {
            num: o.den,
            den: o.num,
        })
    }

    /// The exact integer this rational represents, or `None` if it is not one.
    fn to_i64(self) -> Option<i64> {
        (self.den == 1).then(|| i64::try_from(self.num).expect("coordinate outside i64"))
    }
}

fn gcd(a: u128, b: u128) -> u128 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.max(1)
}

/// One equation: `sum(coefficient * name) = rhs`, for x and y at once.
///
/// The two coordinates share a coefficient matrix, so they are eliminated
/// together with two right-hand sides rather than solved twice.
#[derive(Clone, Debug)]
struct Equation {
    /// Sorted by variable index, never holding a zero coefficient.
    terms: Vec<(usize, Rat)>,
    rhs: [Rat; 2],
}

impl Equation {
    /// Sorts terms and drops zero coefficients, upholding the field invariant.
    fn new(mut terms: Vec<(usize, Rat)>, rhs: [Rat; 2]) -> Equation {
        terms.sort_by_key(|&(v, _)| v);
        terms.retain(|&(_, c)| !c.is_zero());
        Equation { terms, rhs }
    }

    fn coefficient(&self, var: usize) -> Option<Rat> {
        self.terms
            .binary_search_by_key(&var, |&(v, _)| v)
            .ok()
            .map(|i| self.terms[i].1)
    }

    /// Scale so that `var` has coefficient 1.
    fn normalise(&mut self, var: usize) {
        let c = self.coefficient(var).expect("pivot not present");
        for (_, coef) in &mut self.terms {
            *coef = coef.div(c);
        }
        self.rhs = [self.rhs[0].div(c), self.rhs[1].div(c)];
    }

    /// Subtract `factor * pivot` from this equation, clearing the pivot's variable.
    fn eliminate(&mut self, pivot: &Equation, factor: Rat) {
        let mut merged: Vec<(usize, Rat)> =
            Vec::with_capacity(self.terms.len() + pivot.terms.len());
        let (mut a, mut b) = (0, 0);
        while a < self.terms.len() || b < pivot.terms.len() {
            let take_a = b >= pivot.terms.len()
                || (a < self.terms.len() && self.terms[a].0 <= pivot.terms[b].0);
            let take_b = a >= self.terms.len()
                || (b < pivot.terms.len() && pivot.terms[b].0 <= self.terms[a].0);
            let (var, coef) = match (take_a, take_b) {
                (true, true) => {
                    let v = self.terms[a].1.sub(factor.mul(pivot.terms[b].1));
                    let var = self.terms[a].0;
                    a += 1;
                    b += 1;
                    (var, v)
                }
                (true, false) => {
                    let t = self.terms[a];
                    a += 1;
                    (t.0, t.1)
                }
                _ => {
                    let t = pivot.terms[b];
                    b += 1;
                    (t.0, Rat::ZERO.sub(factor.mul(t.1)))
                }
            };
            if !coef.is_zero() {
                merged.push((var, coef));
            }
        }
        self.terms = merged;
        self.rhs = [
            self.rhs[0].sub(factor.mul(pivot.rhs[0])),
            self.rhs[1].sub(factor.mul(pivot.rhs[1])),
        ];
    }
}

/// Every location the whole system of rules pins down to an exact lattice point.
///
/// The system is underdetermined overall — plenty of names are only ever
/// constrained relative to each other — so this returns just the names that
/// come out uniquely determined, and silently drops any that land on a
/// half-coordinate (an `is between` whose endpoints have an odd coordinate sum
/// describes a point that does not exist, exactly as [`midpoint`] asserts).
fn solve_system<'a>(doc: &Document<'a>) -> HashMap<&'a str, Point> {
    // Index every name, defined or merely referenced. BTreeMap keeps the
    // numbering deterministic, so the pivot order is reproducible.
    let mut index: std::collections::BTreeMap<&'a str, usize> = std::collections::BTreeMap::new();
    let mut names: Vec<&'a str> = Vec::new();
    fn intern<'a>(
        n: &'a str,
        index: &mut std::collections::BTreeMap<&'a str, usize>,
        names: &mut Vec<&'a str>,
    ) -> usize {
        *index.entry(n).or_insert_with(|| {
            names.push(n);
            names.len() - 1
        })
    }
    let mut rows: Vec<Equation> = Vec::new();
    for (&subject, rules) in doc {
        let s = intern(subject, &mut index, &mut names);
        for &rule in rules {
            let (terms, rhs) = match rule {
                Rule::At(p) => (vec![(s, Rat::int(1))], [Rat::int(p.0), Rat::int(p.1)]),
                Rule::From(d, anchor) => {
                    let a = intern(anchor, &mut index, &mut names);
                    (
                        vec![(s, Rat::int(1)), (a, Rat::int(-1))],
                        [Rat::int(d.0), Rat::int(d.1)],
                    )
                }
                Rule::Between(x, y) => {
                    let (bx, by) = (
                        intern(x, &mut index, &mut names),
                        intern(y, &mut index, &mut names),
                    );
                    // 2*subject - x - y = 0, collapsing the x == y case.
                    let mut t = vec![(s, Rat::int(2))];
                    for v in [bx, by] {
                        match t.iter_mut().find(|(var, _)| *var == v) {
                            Some((_, c)) => *c = c.sub(Rat::int(1)),
                            None => t.push((v, Rat::int(-1))),
                        }
                    }
                    (t, [Rat::ZERO, Rat::ZERO])
                }
            };
            rows.push(Equation::new(terms, rhs));
        }
    }

    // Gauss-Jordan. Always pivoting on the sparsest remaining equation keeps
    // these rules fill-free in practice: rows never grow past three terms.
    let mut pending: Vec<usize> = (0..rows.len()).collect();
    let mut settled: Vec<usize> = Vec::new();
    while !pending.is_empty() {
        let pick = *pending
            .iter()
            .min_by_key(|&&i| (rows[i].terms.len(), i))
            .unwrap();
        pending.retain(|&i| i != pick);
        if rows[pick].terms.is_empty() {
            // 0 == rhs: redundant if the rhs is zero too, otherwise the
            // instructions contradict themselves.
            assert!(
                rows[pick].rhs[0].is_zero() && rows[pick].rhs[1].is_zero(),
                "the instructions contradict themselves"
            );
            continue;
        }
        let var = rows[pick].terms[0].0;
        rows[pick].normalise(var);
        let pivot = rows[pick].clone();
        for &i in pending.iter().chain(settled.iter()) {
            if let Some(f) = rows[i].coefficient(var) {
                rows[i].eliminate(&pivot, f);
            }
        }
        settled.push(pick);
    }

    // A name is determined exactly when some fully reduced row mentions it alone.
    let mut placed: HashMap<&'a str, Point> = HashMap::new();
    for row in &rows {
        if let [(var, coef)] = row.terms[..] {
            let (x, y) = (row.rhs[0].div(coef), row.rhs[1].div(coef));
            if let (Some(x), Some(y)) = (x.to_i64(), y.to_i64()) {
                if let Some(&prev) = placed.get(names[var]) {
                    assert!(
                        prev == (x, y),
                        "{} is pinned to two different points",
                        names[var]
                    );
                }
                placed.insert(names[var], (x, y));
            }
        }
    }
    placed
}

/// The location the puzzle asks about.
const SHOVEL: &str = "SHOVEL";

/// The marker the barrel is buried under: named by the rules, never defined by them.
const CROSS: &str = "X";

fn find(input: &str, target: &str) -> String {
    let doc = parse(input);
    let (x, y) =
        locate(&doc, target).unwrap_or_else(|| panic!("the instructions never pin down {target}"));
    format!("{x},{y}")
}

fn part1(input: &str) -> impl std::fmt::Display {
    find(input, SHOVEL)
}

fn part2(input: &str) -> impl std::fmt::Display {
    let doc = parse(input);
    let (x, y) = *solve_system(&doc)
        .get(CROSS)
        .unwrap_or_else(|| panic!("the instructions never pin down {CROSS}"));
    format!("{x},{y}")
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

    /// The puzzle's example. `G` depends on `H`, which is never defined, and
    /// the rules are deliberately out of dependency order.
    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE).to_string(), "10185,13797");
    }

    #[test]
    fn example_resolves_every_step_of_the_walkthrough() {
        // The puzzle spells out each intermediate location, so pin them all:
        // a wrong total only says some step is wrong, these name which.
        let doc = parse(EXAMPLE);
        for (n, want) in [
            ("A", (10606, 13707)),
            ("B", (10623, 13546)),
            ("D", (10501, 13717)),
            ("C", (10410, 13777)),
            ("E", (10379, 13888)),
            ("F", (9960, 13817)),
            ("SHOVEL", (10185, 13797)),
        ] {
            assert_eq!(locate(&doc, n), Some(want), "location {n}");
        }
    }

    #[test]
    fn an_undefined_dependency_is_unresolvable_not_a_panic() {
        // `G is +0,-0 from H` with no rule for H. The example includes this
        // on purpose: resolution must fail softly, or the extra instructions
        // the Elf warned about take the whole run down.
        let doc = parse(EXAMPLE);
        assert_eq!(locate(&doc, "G"), None, "G depends on undefined H");
        assert_eq!(locate(&doc, "H"), None, "H has no rule at all");
        assert_eq!(locate(&doc, "NOSUCHPLACE"), None, "never mentioned");
        // ...and an unresolvable name does not poison its neighbours.
        assert_eq!(locate(&doc, "SHOVEL"), Some((10185, 13797)));
    }

    #[test]
    fn zero_offsets_and_explicit_signs_parse() {
        let doc = parse("P is at 5,7\nQ is +0,-0 from P\nR is -0,+0 from Q\nS is +3,-4 from R");
        assert_eq!(locate(&doc, "Q"), Some((5, 7)), "+0,-0 is a no-op");
        assert_eq!(locate(&doc, "R"), Some((5, 7)), "-0,+0 is a no-op");
        assert_eq!(locate(&doc, "S"), Some((8, 3)));
    }

    #[test]
    fn negative_results_are_fine() {
        // Nothing says a location stays in the positive quadrant.
        let doc = parse("P is at 2,3\nQ is -10,-20 from P\nM is between P and Q");
        assert_eq!(locate(&doc, "Q"), Some((-8, -17)));
        assert_eq!(locate(&doc, "M"), Some((-3, -7)));
    }

    #[test]
    fn order_of_rules_does_not_matter() {
        // The real input is shuffled, so dependencies routinely appear after
        // the rules that use them.
        let forwards = "A is at 0,0\nB is +4,+8 from A\nC is between A and B";
        let backwards = "C is between A and B\nB is +4,+8 from A\nA is at 0,0";
        assert_eq!(find(forwards, "C"), "2,4");
        assert_eq!(find(backwards, "C"), "2,4");
    }

    #[test]
    fn keeps_every_rule_for_a_name() {
        // Two routes to D, agreeing. Overwriting on insert would keep one
        // arbitrarily; both must be stored and both must give the same answer.
        let doc = parse("A is at 0,0\nB is at 10,20\nD is between A and B\nD is +5,+10 from A");
        assert_eq!(doc["D"].len(), 2, "both rules for D retained");
        assert_eq!(locate(&doc, "D"), Some((5, 10)));
    }

    #[test]
    fn falls_through_a_dead_end_rule_to_a_working_one() {
        // First rule for D leads nowhere; the second must still be tried.
        let first_dead = "A is at 0,0\nB is at 10,20\nD is +1,+1 from GHOST\nD is between A and B";
        assert_eq!(find(first_dead, "D"), "5,10");
        // ...and in the other order, so this is not just "last rule wins".
        let second_dead = "A is at 0,0\nB is at 10,20\nD is between A and B\nD is +1,+1 from GHOST";
        assert_eq!(find(second_dead, "D"), "5,10");
    }

    #[test]
    fn a_cycle_is_unresolvable_rather_than_a_hang() {
        let doc = parse("A is between B and C\nB is +1,+1 from A\nC is at 0,0");
        assert_eq!(locate(&doc, "A"), None, "A needs B needs A");
        assert_eq!(locate(&doc, "B"), None);
        assert_eq!(locate(&doc, "C"), Some((0, 0)), "C is still fine");
    }

    #[test]
    fn a_cycle_does_not_block_a_second_working_rule() {
        // A's first rule is circular, its second is not. Caching the circular
        // failure would wrongly make A unresolvable, which is why only
        // successes are memoised.
        let doc = parse("A is +1,+1 from B\nB is +1,+1 from A\nA is at 7,9");
        assert_eq!(locate(&doc, "A"), Some((7, 9)));
        assert_eq!(locate(&doc, "B"), Some((8, 10)), "B resolves through A");
    }

    #[test]
    fn a_self_referential_rule_is_unresolvable() {
        let doc = parse("A is +1,+1 from A\nB is at 1,1");
        assert_eq!(locate(&doc, "A"), None);
    }

    #[test]
    fn multi_character_names_are_not_split() {
        // Names run 1 to 6 capitals in the real input, so nothing may assume
        // a single letter -- and a name must not be confused with a keyword.
        let doc = parse("X is at 1,2\nSHOVEL is between X and ATFROM\nATFROM is at 3,4");
        assert_eq!(locate(&doc, "SHOVEL"), Some((2, 3)));
        assert_eq!(locate(&doc, "ATFROM"), Some((3, 4)));
    }

    /// Resolve every name by repeatedly firing rules whose dependencies are
    /// already known, which is the whole-document alternative to following
    /// the rules from one target.
    ///
    /// Kept in the tests as an independent derivation: it shares no code with
    /// `locate`, has no recursion and no cycle handling, yet must agree
    /// wherever it resolves anything.
    fn resolve_everything<'a>(doc: &Document<'a>) -> HashMap<&'a str, Point> {
        let mut known: HashMap<&str, Point> = HashMap::new();
        loop {
            let mut progressed = false;
            for (&n, rules) in doc {
                if known.contains_key(n) {
                    continue;
                }
                let value = rules.iter().find_map(|&rule| match rule {
                    Rule::At(p) => Some(p),
                    Rule::From(d, a) => known.get(a).map(|p| (p.0 + d.0, p.1 + d.1)),
                    Rule::Between(a, b) => known
                        .get(a)
                        .zip(known.get(b))
                        .map(|(&a, &b)| midpoint(a, b)),
                });
                if let Some(p) = value {
                    known.insert(n, p);
                    progressed = true;
                }
            }
            // Each pass either learns a location or learns nothing ever again.
            if !progressed {
                return known;
            }
        }
    }

    #[test]
    fn following_the_rules_agrees_with_resolving_the_whole_document() {
        let doc = parse(EXAMPLE);
        let all = resolve_everything(&doc);
        for &n in doc.keys() {
            assert_eq!(
                locate(&doc, n),
                all.get(n).copied(),
                "the two methods disagree about {n}"
            );
        }
        assert_eq!(all.get("SHOVEL"), Some(&(10185, 13797)));
        assert!(!all.contains_key("G"), "G must stay unresolved");
    }

    /// Build a document of `n` chained locations with shuffled rules, extra
    /// dead-end rules, and a known answer for every name.
    ///
    /// Reaches the real input's scale and awkwardness, which the eight-line
    /// example cannot, and stays runnable where `input.txt` is gitignored.
    fn synthetic(n: usize) -> (String, Vec<(String, Point)>) {
        let mut state = 0x2026_u64;
        let mut next = move || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            (state >> 33) as usize
        };
        let label = |i: usize| {
            // Capitals only, and long enough that no two collide.
            let mut s = String::new();
            let mut k = i;
            loop {
                s.push((b'A' + (k % 26) as u8) as char);
                k /= 26;
                if k == 0 {
                    break s;
                }
            }
        };

        let mut lines: Vec<String> = Vec::new();
        let mut truth: Vec<(String, Point)> = Vec::new();

        // Alternate the two derived forms so both are exercised in depth.
        truth.push((label(0), (10_000, -10_000)));
        lines.push(format!("{} is at 10000,-10000", label(0)));
        truth.push((label(1), (4, 8)));
        lines.push(format!("{} is at 4,8", label(1)));
        for i in 2..n {
            let (dx, dy) = ((next() % 801) as i64 - 400, (next() % 801) as i64 - 400);
            let prev = truth[i - 1].1;
            if i % 2 == 0 {
                // Keep both sums even so the midpoint stays exact.
                let far = (prev.0 + 2 * dx, prev.1 + 2 * dy);
                lines.push(format!("{} is at {},{}", label(n + i), far.0, far.1));
                truth.push((label(i), (prev.0 + dx, prev.1 + dy)));
                lines.push(format!(
                    "{} is between {} and {}",
                    label(i),
                    label(i - 1),
                    label(n + i)
                ));
            } else {
                truth.push((label(i), (prev.0 + dx, prev.1 + dy)));
                lines.push(format!(
                    "{} is {:+},{:+} from {}",
                    label(i),
                    dx,
                    dy,
                    label(i - 1)
                ));
            }
            // Noise: a second rule for this name that leads nowhere. Resolution
            // must fall through it, and it must not change any answer.
            if i % 3 == 0 {
                lines.push(format!("{} is +1,+1 from {}", label(i), label(9 * n + i)));
            }
        }
        for i in (1..lines.len()).rev() {
            lines.swap(i, next() % (i + 1));
        }
        (lines.join("\n"), truth)
    }

    #[test]
    fn synthetic_documents_resolve_exactly_as_planted() {
        for n in [2, 3, 50, 600] {
            let (doc_text, truth) = synthetic(n);
            let doc = parse(&doc_text);
            for (name, want) in &truth {
                assert_eq!(
                    locate(&doc, name.as_str()),
                    Some(*want),
                    "{n}-location document, name {name}"
                );
            }
        }
    }

    #[test]
    fn both_methods_agree_on_a_large_noisy_document() {
        let (doc_text, truth) = synthetic(600);
        let doc = parse(&doc_text);
        let all = resolve_everything(&doc);
        for &n in doc.keys() {
            assert_eq!(locate(&doc, n), all.get(n).copied(), "disagreement on {n}");
        }
        // The planted answers must survive the whole-document route too.
        for (name, want) in &truth {
            assert_eq!(all.get(name.as_str()), Some(want), "{name}");
        }
    }

    /// `Z` followed by `i` in base 26 as capitals: unique, and distinct from
    /// the `A` that anchors the chain.
    fn chain_label(i: usize) -> String {
        let mut s = String::from("Z");
        let mut k = i;
        loop {
            s.push((b'A' + (k % 26) as u8) as char);
            k /= 26;
            if k == 0 {
                return s;
            }
        }
    }

    /// A chain of `depth` locations, each one offset from the last.
    fn chain(depth: usize) -> String {
        let mut lines = vec!["A is at 0,0".to_string()];
        for i in 1..depth {
            let prev = if i == 1 {
                "A".to_string()
            } else {
                chain_label(i - 1)
            };
            lines.push(format!("{} is +1,+2 from {prev}", chain_label(i)));
        }
        lines.join("\n")
    }

    #[test]
    fn resolves_chains_far_deeper_than_the_real_input() {
        // The real input's longest chain is 22 rules. This sits just inside
        // the depth cap, so it also pins the cap down from below: the limit
        // must not bite on a chain the resolver is supposed to handle.
        const DEPTH: usize = MAX_DEPTH - 1;
        let text = chain(DEPTH);
        let doc = parse(&text);
        assert_eq!(
            locate(&doc, &chain_label(DEPTH - 1)),
            Some(((DEPTH - 1) as i64, 2 * (DEPTH - 1) as i64))
        );
    }

    #[test]
    #[should_panic(expected = "deeper than 1000")]
    fn refuses_a_chain_deeper_than_the_cap() {
        // Without the cap this is a stack overflow: SIGABRT, no message, and
        // nothing to say which input caused it.
        let text = chain(MAX_DEPTH + 100);
        let doc = parse(&text);
        let _ = locate(&doc, &chain_label(MAX_DEPTH + 99));
    }

    #[test]
    #[should_panic(expected = "have no exact midpoint")]
    fn rejects_a_midpoint_that_is_not_a_location() {
        // 0,0 and 1,1 are an odd distance apart, so "exactly halfway" names
        // no location. Rounding would invent one.
        let _ = find("A is at 0,0\nB is at 1,1\nM is between A and B", "M");
    }

    #[test]
    #[should_panic(expected = "never pin down")]
    fn reports_an_unresolvable_target() {
        let _ = find("A is +1,+1 from GHOST", "A");
    }

    #[test]
    #[should_panic(expected = "no rules in the input")]
    fn rejects_an_empty_document() {
        let _ = parse("   \n\n");
    }

    #[test]
    #[should_panic(expected = "rule has no ' is '")]
    fn rejects_a_line_that_is_not_a_rule() {
        let _ = parse("A at 1,2");
    }

    #[test]
    #[should_panic(expected = "unrecognised rule")]
    fn rejects_an_unknown_rule_form() {
        let _ = parse("A is somewhere near B");
    }

    #[test]
    #[should_panic(expected = "without ' and '")]
    fn rejects_between_without_and() {
        let _ = parse("A is between B or C");
    }

    #[test]
    #[should_panic(expected = "not a coordinate pair")]
    fn rejects_a_coordinate_without_a_comma() {
        let _ = parse("A is at 123");
    }

    #[test]
    #[should_panic(expected = "not a signed number")]
    fn rejects_a_non_numeric_coordinate() {
        let _ = parse("A is at 12,xy");
    }

    #[test]
    #[should_panic(expected = "not a location name")]
    fn rejects_a_lowercase_name() {
        let _ = parse("A is +1,+1 from b2");
    }

    // -----------------------------------------------------------------------
    // part 2: solving the rules as equations
    // -----------------------------------------------------------------------

    fn placed(text: &str) -> HashMap<String, Point> {
        let doc = parse(text);
        solve_system(&doc)
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect()
    }

    /// The real input's shape in miniature: the X is never defined, its one
    /// mention sits inside another location's rule, and the two rules for that
    /// location cancel the endpoint they share.
    #[test]
    fn finds_the_cross_by_cancelling_a_shared_endpoint() {
        let got = placed(
            "\
VSPWBT is at 300,400
DFGK is at 100,200
VSPWBT is between FTH and DFGK
RDJ is -1,-262 from FTH
HFMTW is between RDJ and CM
HFMTW is between X and CM",
        );
        // Running `between` backwards: FTH = 2*VSPWBT - DFGK.
        assert_eq!(got.get("FTH"), Some(&(500, 600)), "FTH");
        assert_eq!(got.get("RDJ"), Some(&(499, 338)), "RDJ");
        // HFMTW's two rules share CM, so it cancels and X == RDJ, even though
        // neither HFMTW nor CM is ever pinned down.
        assert_eq!(got.get("X"), Some(&(499, 338)), "X");
        assert_eq!(got.get("CM"), None, "CM must stay unplaced");
        assert_eq!(got.get("HFMTW"), None, "HFMTW must stay unplaced");
    }

    /// The cancellation is the whole point of part 2, so check part 1's
    /// resolver genuinely cannot do it. If `locate` ever learns to, this test
    /// fails loudly rather than leaving part 2 as dead weight.
    #[test]
    fn part1s_resolver_cannot_reach_the_cross() {
        let text = "\
VSPWBT is at 300,400
DFGK is at 100,200
VSPWBT is between FTH and DFGK
RDJ is -1,-262 from FTH
HFMTW is between RDJ and CM
HFMTW is between X and CM";
        let doc = parse(text);
        assert_eq!(locate(&doc, "X"), None);
        assert_eq!(locate(&doc, "FTH"), None);
    }

    /// Two rules with the same offset from the same anchor make their subjects
    /// the same point. That alone pins neither down.
    #[test]
    fn a_shared_offset_relates_without_placing() {
        let got = placed(
            "\
RDJ is -1,-262 from FTH
RRP is -1,-262 from FTH",
        );
        assert!(got.is_empty(), "nothing is anchored, so nothing is placed");
    }

    #[test]
    fn solving_the_whole_system_agrees_with_locate() {
        // Everything `locate` resolves, the solver must place identically; it
        // may place strictly more, since it also runs the rules backwards.
        for n in [2, 3, 50, 600] {
            let (text, truth) = synthetic(n);
            let doc = parse(&text);
            let got = solve_system(&doc);
            for (name, want) in &truth {
                assert_eq!(
                    got.get(name.as_str()),
                    Some(want),
                    "{name} in synthetic({n})"
                );
            }
            let defined: Vec<&str> = doc.keys().copied().collect();
            for name in defined {
                if let Some(point) = locate(&doc, name) {
                    assert_eq!(
                        got.get(name),
                        Some(&point),
                        "{name} disagrees in synthetic({n})"
                    );
                }
            }
        }
    }

    #[test]
    fn example_part2_has_no_cross_to_find() {
        // The example document never mentions an X, so part 2 has nothing to
        // pin down and must say so rather than invent a point.
        let doc = parse(EXAMPLE);
        assert_eq!(solve_system(&doc).get(CROSS), None);
    }

    #[test]
    #[should_panic(expected = "never pin down X")]
    fn part2_refuses_a_document_without_a_cross() {
        let _ = part2(EXAMPLE).to_string();
    }

    /// An `is between` whose endpoints have an odd coordinate sum describes a
    /// point halfway between two lattice points, which does not exist. The
    /// solver must drop it, matching `midpoint`'s assertion in part 1.
    #[test]
    fn a_half_integer_point_is_not_a_location() {
        let got = placed(
            "\
A is at 0,0
B is at 1,1
M is between A and B",
        );
        assert_eq!(got.get("A"), Some(&(0, 0)));
        assert_eq!(got.get("B"), Some(&(1, 1)));
        assert_eq!(got.get("M"), None, "0.5,0.5 is not a location");
    }

    #[test]
    fn a_name_constrained_only_relatively_is_left_unplaced() {
        let got = placed("A is +1,+1 from B");
        assert!(got.is_empty());
    }

    #[test]
    #[should_panic(expected = "contradict themselves")]
    fn rejects_instructions_that_contradict_themselves() {
        let _ = placed(
            "\
A is at 1,1
A is at 2,2",
        );
    }

    /// Duplicate rules that agree are redundant, not contradictory: the second
    /// reduces to 0 == 0 and must be discarded quietly.
    #[test]
    fn redundant_duplicate_rules_are_harmless() {
        let got = placed(
            "\
A is at 1,1
A is at 1,1
B is +2,+3 from A
B is +2,+3 from A",
        );
        assert_eq!(got.get("A"), Some(&(1, 1)));
        assert_eq!(got.get("B"), Some(&(3, 4)));
    }

    #[test]
    fn a_cycle_of_offsets_still_places_a_consistent_loop() {
        // A - B = (1,1) and B - A = (-1,-1) is consistent but anchors nothing.
        let got = placed(
            "\
A is +1,+1 from B
B is -1,-1 from A",
        );
        assert!(got.is_empty());
    }

    #[test]
    fn rational_arithmetic_stays_exact() {
        let third = Rat::new(1, 3);
        assert_eq!(third.add(third).add(third), Rat::int(1));
        assert_eq!(Rat::new(2, 4), Rat::new(1, 2));
        assert_eq!(Rat::new(-1, -2), Rat::new(1, 2));
        assert_eq!(Rat::new(1, -2), Rat::new(-1, 2));
        assert_eq!(Rat::new(4, 2).to_i64(), Some(2));
        assert_eq!(Rat::new(1, 2).to_i64(), None);
        assert_eq!(
            Rat::int(7).div(Rat::int(2)).mul(Rat::int(2)).to_i64(),
            Some(7)
        );
    }
}
