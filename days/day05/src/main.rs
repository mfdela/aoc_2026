//! Advent of Code 2026 - Day 5
//! https://adventofcode.com/2026/day/5

use std::collections::HashSet;

/// One button on the fancy microwave.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Button {
    /// `[A]`: append A's digits. `scale` is `10^digits(A)`, so a button
    /// written `[09]` keeps its leading zero.
    Append { value: u64, scale: u64 },
    /// `[*A]`
    Mul(u64),
    /// `[/A]`, floored.
    Div(u64),
    /// `[A->B]`: rewrite the decimal digits.
    Replace(String, String),
    /// `[oct]`
    Oct,
    /// `[bksp]`
    Bksp,
}

/// Digits of a button label, e.g. the `6` of `[*6]`.
fn number(s: &str, what: &str) -> u64 {
    assert!(
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()),
        "{what} is not a number: {s:?}"
    );
    s.parse().expect("digits fit in u64")
}

/// One button from the text between its brackets.
fn button(body: &str) -> Button {
    // `->` must be tried first: `1->9` also starts with a digit, so the
    // append branch below would otherwise swallow it as `[1]`.
    if let Some((from, to)) = body.split_once("->") {
        number(from, "replacement source");
        number(to, "replacement target");
        return Button::Replace(from.to_string(), to.to_string());
    }
    if let Some(n) = body.strip_prefix('*') {
        return Button::Mul(number(n, "multiplier"));
    }
    if let Some(n) = body.strip_prefix('/') {
        let d = number(n, "divisor");
        assert!(d != 0, "button would divide by zero: {body:?}");
        return Button::Div(d);
    }
    match body {
        "oct" => Button::Oct,
        "bksp" => Button::Bksp,
        digits => Button::Append {
            value: number(digits, "button"),
            scale: 10u64.pow(digits.len() as u32),
        },
    }
}

/// The microwave's buttons, written `[A] [*B] [oct] ...` on one line.
fn parse(input: &str) -> Vec<Button> {
    let buttons: Vec<Button> = input
        .split_whitespace()
        .map(|token| {
            let body = token
                .strip_prefix('[')
                .and_then(|t| t.strip_suffix(']'))
                .unwrap_or_else(|| panic!("button is not bracketed: {token:?}"));
            button(body)
        })
        .collect();
    assert!(!buttons.is_empty(), "no buttons");
    buttons
}

/// The screen shows at most four digits.
const SCREEN: u64 = 9_999;

/// The displayed value after pressing `button`, on a screen that cannot show
/// anything above `limit`.
///
/// A press that would overflow the screen does nothing at all, so the old
/// value is returned unchanged. Part 1 passes `u64::MAX`: it imposes no limit,
/// and three presses cannot reach 1000 anyway.
fn press(value: u64, button: &Button, limit: u64) -> u64 {
    let pressed = match button {
        // From 0 the display is *replaced*, not appended to, so `[9]` on a
        // fresh screen gives 9 rather than 09. Every path starts at 0, so
        // this case fires on the very first press.
        Button::Append { value: a, scale } => {
            if value == 0 {
                *a
            } else {
                value * scale + a
            }
        }
        Button::Mul(a) => value * a,
        Button::Div(a) => value / a,
        Button::Replace(from, to) => value
            .to_string()
            .replace(from.as_str(), to.as_str())
            .parse()
            .expect("rewritten digits are still a number"),
        // Not a base conversion: the octal *glyphs* are read back as a
        // decimal number, so 123 -> 173 -> 255. The value usually grows,
        // because octal needs more digits than decimal.
        Button::Oct => format!("{value:o}")
            .parse()
            .expect("octal digits are decimal digits"),
        // Covers all three stated cases at once: 26 -> 2, a lone 2 -> 0,
        // and 0 -> 0.
        Button::Bksp => value / 10,
    };
    if pressed > limit {
        value
    } else {
        pressed
    }
}

/// Every value reachable from 0 in at most `presses` presses, on a screen
/// limited to `limit`.
///
/// A value is expanded only the first time it is seen. That is sound for a
/// "within N presses" question: if `v` is first reached at depth `d' < d`,
/// the budget left over is larger (`N - d' > N - d`), so expanding at `d'`
/// covers everything expanding at `d` would have.
///
/// Stops as soon as a round discovers nothing new, which is what makes an
/// unbounded budget terminate: the screen caps the state space at
/// `limit + 1` values, so the set must reach a fixed point.
fn reachable(buttons: &[Button], limit: u64, presses: usize) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0u64];
    for _ in 0..presses {
        let mut next = Vec::new();
        for &value in &frontier {
            for button in buttons {
                let pressed = press(value, button, limit);
                if seen.insert(pressed) {
                    next.push(pressed);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }
    seen
}

fn part1(input: &str) -> impl std::fmt::Display {
    reachable(&parse(input), u64::MAX, 3).iter().sum::<u64>()
}

fn part2(input: &str) -> impl std::fmt::Display {
    reachable(&parse(input), SCREEN, usize::MAX)
        .iter()
        .sum::<u64>()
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

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    /// Press one button, written as it appears between brackets, on an
    /// unlimited screen.
    fn p(value: u64, body: &str) -> u64 {
        press(value, &button(body), u64::MAX)
    }

    /// The same, on the real four-digit screen.
    fn capped(value: u64, body: &str) -> u64 {
        press(value, &button(body), SCREEN)
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE).to_string(), "4268");
    }

    #[test]
    fn example_reaches_exactly_these_values() {
        // The puzzle lists the whole set, so pin the set rather than just the
        // sum: a wrong total then names the number that is wrong.
        let mut got: Vec<u64> = reachable(&parse(EXAMPLE), u64::MAX, 3)
            .into_iter()
            .collect();
        got.sort_unstable();
        assert_eq!(
            got,
            [
                0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
                999
            ]
        );
        assert_eq!(got.iter().sum::<u64>(), 4268);
    }

    #[test]
    fn append_replaces_zero_but_appends_otherwise() {
        assert_eq!(p(0, "3"), 3, "a fresh screen is replaced, not appended to");
        assert_eq!(p(3, "3"), 33);
        assert_eq!(
            p(1, "09"),
            109,
            "a multi-digit label keeps its leading zero"
        );
        assert_eq!(p(12, "34"), 1234);
    }

    #[test]
    fn multiply_and_divide() {
        assert_eq!(p(0, "*11"), 0, "0 stays 0");
        assert_eq!(p(123, "*11"), 1353);
        assert_eq!(p(118, "/7"), 16, "division floors");
        assert_eq!(p(16, "/7"), 2);
        assert_eq!(p(0, "/7"), 0);
    }

    #[test]
    fn replace_rewrites_every_occurrence() {
        assert_eq!(p(101, "1->8"), 808);
        assert_eq!(p(0, "0->8"), 8);
        assert_eq!(p(95, "9->0"), 5, "a leading zero vanishes on reparse");
        assert_eq!(
            p(123, "7->8"),
            123,
            "an absent digit leaves the value alone"
        );
    }

    #[test]
    fn oct_reads_the_octal_digits_as_a_decimal_number() {
        assert_eq!(p(123, "oct"), 173);
        assert_eq!(p(173, "oct"), 255);
        assert_eq!(p(81, "oct"), 121, "81 == 0o121");
        assert_eq!(p(0, "oct"), 0);
    }

    #[test]
    fn backspace_is_division_by_ten() {
        assert_eq!(p(26, "bksp"), 2);
        assert_eq!(p(2, "bksp"), 0, "a lone digit becomes 0");
        assert_eq!(p(0, "bksp"), 0, "and 0 stays 0");
    }

    #[test]
    fn zero_is_almost_a_dead_end() {
        // Only a digit button escapes a fresh screen with these buttons:
        // multiply and divide keep it at 0, backspace and oct are no-ops,
        // and "0" contains no 1 for [1->9] to rewrite.
        for body in ["*9", "/2", "1->9", "oct", "bksp"] {
            assert_eq!(p(0, body), 0, "[{body}] should leave 0 alone");
        }
        assert_eq!(p(0, "9"), 9);
    }

    #[test]
    fn parses_every_button_kind() {
        assert_eq!(
            parse(EXAMPLE),
            [
                Button::Append {
                    value: 9,
                    scale: 10
                },
                Button::Mul(9),
                Button::Div(2),
                Button::Replace("1".to_string(), "9".to_string()),
                Button::Oct,
                Button::Bksp,
            ]
        );
    }

    #[test]
    fn replace_is_not_mistaken_for_append() {
        // "1->9" starts with a digit, so the append branch must not claim it.
        assert_eq!(
            parse("[1->9]"),
            [Button::Replace("1".to_string(), "9".to_string())]
        );
    }

    #[test]
    fn a_bigger_budget_only_adds_values() {
        let buttons = parse(EXAMPLE);
        let no_limit = u64::MAX;
        assert_eq!(
            reachable(&buttons, no_limit, 0),
            HashSet::from([0]),
            "0 presses"
        );
        let two = reachable(&buttons, no_limit, 2);
        let three = reachable(&buttons, no_limit, 3);
        assert!(two.is_subset(&three));
        assert_eq!(
            [1, 2, 6, 22],
            [0, 1, 2, 3].map(|n| reachable(&buttons, no_limit, n).len()),
            "set size after 0, 1, 2 and 3 presses"
        );
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE).to_string(), "35332647");
    }

    #[test]
    fn a_press_that_would_overflow_the_screen_does_nothing() {
        assert_eq!(capped(4096, "*2"), 8192, "still four digits");
        assert_eq!(capped(8192, "*2"), 8192, "16384 would need five");
        assert_eq!(capped(999, "9"), 9999, "appending fits exactly");
        assert_eq!(capped(9999, "9"), 9999, "appending no longer fits");
        assert_eq!(capped(9999, "oct"), 9999, "0o23417 would need five");
    }

    #[test]
    fn the_screen_cannot_overflow_within_three_presses() {
        // Part 1 never mentions the four-digit screen, and it cannot matter:
        // three presses top out at 999, so part 1's answer is the same
        // whether the cap is applied or not.
        let buttons = parse(EXAMPLE);
        let uncapped = reachable(&buttons, u64::MAX, 3);
        assert_eq!(uncapped, reachable(&buttons, SCREEN, 3));
        assert_eq!(uncapped.iter().copied().max(), Some(999));
    }

    #[test]
    fn part2_is_the_closure_under_every_button() {
        let buttons = parse(EXAMPLE);
        let set = reachable(&buttons, SCREEN, usize::MAX);
        assert_eq!(set.len(), 8040);
        assert!(
            set.iter().all(|&v| v <= SCREEN),
            "nothing exceeds the screen"
        );
        // A fixed point: no button escapes the set from anywhere inside it.
        for &value in &set {
            for b in &buttons {
                let pressed = press(value, b, SCREEN);
                assert!(set.contains(&pressed), "{value} -> {pressed} escapes");
            }
        }
        // The early exit on an exhausted frontier must match a budget large
        // enough to saturate on its own.
        assert_eq!(set, reachable(&buttons, SCREEN, 100));
    }

    #[test]
    #[should_panic(expected = "not bracketed")]
    fn rejects_unbracketed_tokens() {
        let _ = parse("9");
    }

    #[test]
    #[should_panic(expected = "divide by zero")]
    fn rejects_division_by_zero() {
        let _ = parse("[/0]");
    }

    #[test]
    #[should_panic(expected = "is not a number")]
    fn rejects_unknown_buttons() {
        let _ = parse("[wat]");
    }

    #[test]
    #[should_panic(expected = "no buttons")]
    fn rejects_empty_input() {
        let _ = parse("");
    }
}
