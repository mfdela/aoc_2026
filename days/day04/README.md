# Day 4: Perilous Pier

https://adventofcode.com/2026/day/4

| part | answer | notes |
| ---- | ------ | ----- |
| 1    |        | minimum period under `?` wildcards, summed; O(len^2) per barcode |
| 2    |        | the newlines were noise: one 20,000-char barcode, same core |

The printer emits `t[i % p]` at position `i`, so positions sharing a residue
mod `p` are printed from one slot of `t` and cannot differ. A `p`-instruction
program therefore exists iff every residue class holds at most one *distinct*
known color — `?` demands nothing, and many known positions in a class are fine
as long as they agree. The answer per barcode is the smallest such `p`.

Two traps:

- **KMP/Z borders do not apply.** `?` matching is non-transitive (`r ~ ? ~ o`
  but `r != o`), which breaks the failure-function argument. A naive
  "KMP where `?` matches anything" reports 1 for both `r?o` (truth 3) and
  `o??v???y` (truth 5) — wrong, not merely slow.
- **Validity is not monotone in `p`,** so there is nothing to binary search. A
  conflict at distance `d` rules out only the divisors of `d`: `r??????o` has a
  single conflict at distance 7, excluding just `p = 1` and `p = 7`, so it costs
  2. 595 of the 4072 real barcodes have some `p` valid with `p + 1` invalid.

Equivalent formulation used to cross-check: let `D` be the distances `d` where
some pair `s[i]`, `s[i+d]` is known and differing; then the answer is the least
`p` having no multiple in `D`. Both agree on all 4072 lines.

Verification: `matches_brute_force_on_every_short_barcode` checks
`min_instructions` against an exponential reference that enumerates every
program, exhaustively over all 9,840 barcodes in `{r, o, ?}^1..8`. Two colors
suffice there — a barcode over `{r, o, ?}` never needs a third, and free slots
take any color without changing the program length.

## Part 2

The document was one barcode all along, so part 2 is `min_instructions` on the
lines concatenated — the part 1 core takes a slice and needed no change. The
barcode is 20,000 characters, 6,727 of them legible.

O(len^2) would be 4e8 character visits, but the early exit makes it ~350us in
practice: 19,981 of the 19,999 shifts carry a conflict, so nearly every
candidate `p` dies within a few classes. Only 18 shifts are clean, and the
answer is the least `p` whose every multiple is one of them. The bitset
self-correlation route for building `D` was therefore left unimplemented here —
it is the escape hatch if a later puzzle scales the barcode up.
