# Day 5: Rhythmic Factory

https://adventofcode.com/2026/day/5

| part | answer | notes |
| ---- | ------ | ----- |
| 1    |        | depth-3 BFS from 0 over 9 buttons; 820 paths |
| 2    |        | unlimited presses, 4-digit screen; closure over 10k states |

A depth-limited BFS from 0, summing the distinct values reached in at most
three presses. There is no algorithm to find here — 1 + 9 + 81 + 729 = 820
paths — so all the risk is in the button semantics.

The three that bite:

- **`[A]` does not always append.** From 0 the display is *replaced*, so
  `[9]` on a fresh screen gives 9, not 09. Every path starts at 0, so this
  case fires on the very first press.
- **`[oct]` is not a base conversion.** It renders the value in octal and
  reads those glyphs back as a decimal number: 123 -> 173 -> 255. The value
  usually grows, because octal needs more digits than decimal.
- **`[bksp]` is exactly `v / 10`.** Integer division already covers all three
  cases the puzzle spells out: 26 -> 2, a lone 2 -> 0, and 0 -> 0.

Parser trap: `->` must be matched before the append branch, since `1->9` also
starts with a digit and would otherwise parse as `[1]`.

Zero is nearly a dead end. Multiply and divide hold it at 0, `[bksp]` and
`[oct]` are no-ops there, and `"0"` has no `1` for `[1->9]` to rewrite, so
only three of the nine buttons escape a fresh screen — which is why the first
press yields just 3 new values. `zero_is_almost_a_dead_end` pins this.

The BFS expands a value only on first discovery. That is sound for a "within
N presses" question: if `v` is first reached at depth `d' < d`, the leftover
budget is larger, so expanding at `d'` covers everything expanding at `d`
would have.

Verification: the puzzle lists its example's whole reachable set, so
`example_reaches_exactly_these_values` pins all 22 numbers rather than just
the 4268 sum, and every button is tested against the examples in the puzzle
text. Set sizes after 0, 1, 2 and 3 presses are pinned at 1, 2, 6 and 22.

Growth, if the press budget alone had been raised: roughly 5.4x per press,
with the largest value exactly `10^d - 1` (append 9s). Depth 8 is already
354,996 values, and `u64` would overflow near depth 19.

## Part 2

Presses become unlimited, but the screen holds at most four digits and any
press that would overflow it *does nothing* — the value is left alone rather
than the press being illegal. That single rule is what makes the question
answerable: it bounds the state space at 10,000 displays, so "any number of
presses" is just the transitive closure of 0 under the nine buttons. The
growth table above stops mattering entirely.

So part 2 needed no new algorithm, only two parameters on the part 1 code: a
screen `limit` inside `press`, and an unbounded press budget that exits as
soon as a round discovers nothing new. 8,966 of the 10,000 possible displays
are reachable, with the set settling after 13 rounds.

Part 1 passes `u64::MAX` as the limit because its statement imposes none.
That is a real distinction, not laziness — but it cannot change the answer,
since three presses top out at 999. `the_screen_cannot_overflow_within_three_presses`
asserts the capped and uncapped sets are identical at depth 3, so the claim is
checked rather than assumed.

The strongest part 2 test is `part2_is_the_closure_under_every_button`: it
presses every button on every value in the result and asserts the result never
escapes itself. A genuine fixed point is hard to fake, so this catches a
too-small set (missed transitions) and a too-large one (values that should have
been capped away) without hardcoding the expected 8,040 numbers. It also
asserts the early frontier exit agrees with a budget big enough to saturate on
its own, which is the one piece of new control flow.

## Performance: benchmarked, deliberately not applied

`press` does `format!`/`to_string`/`parse` round trips for `[oct]`, `[1->9]`
and `[0->5]`, so the traversal makes roughly 53,000 heap allocations. Both that
and the `HashSet` hashing can be removed:

- octal reinterpretation by peeling base-8 digits and re-laying them base-10
- single-digit replacement by walking powers of ten (leading zeros vanish for
  free, since a zeroed top digit contributes nothing)
- `seen` as a `[bool; 10_000]` instead of a `HashSet<u64>`

Measured as best-of-N on the real input, after cross-checking the arithmetic
helpers against the string versions over all 10,000 displays x 9 buttons:

| variant                    |   time | vs main |
| -------------------------- | -----: | ------: |
| strings + HashSet (main)   | 1494us |      1x |
| strings + bool array       |  918us |   1.63x |
| arithmetic + HashSet       |  908us |   1.65x |
| arithmetic + bool array    |  243us |   6.15x |

The two costs turn out to contribute almost exactly equally — removing either
alone saves ~580us — which is worth knowing, because it means neither change
is individually decisive.

Neither is applied, for structural reasons rather than taste:

- The arithmetic replace only works when both sides are a single digit. Keeping
  the general case means carrying a fast path *and* a string fallback, i.e. a
  second `Replace` variant, to speed up a 1.5ms program.
- The `bool` array needs a small finite limit, but part 1 passes `u64::MAX` as
  its limit. A 10,000-entry array cannot serve both parts, so this change
  forces the single `reachable` driver to fork in two.

A note on the headline timing: `./aoc run 5` reports a single cold run and
varies between 1.65ms and 3.21ms across invocations. The 1494us above is a
steady-state best-of-50, and is the honest figure to compare against.
