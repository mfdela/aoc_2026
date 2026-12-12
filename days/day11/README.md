# Day 11

https://adventofcode.com/2026/day/11

| part | answer | notes |
| ---- | ------ | ----- |
| 1    |        | straight-line interpreter, one pass, 174 instructions |
| 2    |        | backward interval propagation, 62k spans, 9ms |

The warehouse logistics software: a single register `acc`, two instructions,
and an optional guard on each. Initialise `acc` to the item number and run the
program top to bottom; the final value is the location ID.

    acc = acc + X        acc <- acc + X
    acc = X - acc        acc <- X - acc
    ... if acc < Y       run only while acc <  Y
    ... if acc > Y       run only while acc >  Y

Both comparisons are **strict**, so an instruction guarded at its own threshold
never fires -- which is exactly the puzzle's "run it a second time and it does
nothing" (`90 -> 100`, then `100 < 100` is false, so `100` stays).

A failed guard is a **no-op, not a halt**: execution continues to the next line.

    program shape (real input)
    174 instructions
    105  acc = acc + X          85  unconditional
     69  acc = X - acc          42  if acc <        47  if acc >
    operands     -77,955,891,266,874 .. 26,477,756,599,194
    thresholds   -64,814,128,665,807 ..  7,684,059,338,360

Operands reach ~7.8e13, so **`i64` throughout** -- `i32` overflows on the first
line of the real input. Nothing is multiplied, so `i64` has room to spare.

## The structural fact both parts rest on

Every instruction is affine in the accumulator with slope **+-1**: `Add`
translates, `Reverse` reflects. Both are **isometries**. Two consequences, and
part 2 needs both:

- a set of intervals pulled back through an instruction is still a set of
  intervals, and a bounded set stays bounded;
- the whole program is piecewise with slope +-1, so each piece contributes **at
  most one** solution to any target -- which is why a preimage is always finite.

Pinned by `every_instruction_is_affine_in_the_accumulator_with_slope_one`.

## Part 1

A direct transcription of the statement: fold the instructions over the starting
accumulator. 174 instructions, one pass. Nothing to optimise.

The item number is a **parameter** of `locate`, not a baked-in `2026`, because
it is the question being asked -- the program is a function from item number to
location ID.

## Part 2

The question inverts: count **every** location ID producing item number 2026,
over all the integers, negatives included.

Forwards is hopeless. It would mean partitioning the domain up front, and each
of the 89 guards can cut every existing piece, so the piece count runs away long
before the last instruction -- an attempt to materialise that global partition
did not finish.

Backwards is easy, because it starts from a single point. Let `S` be the set of
accumulator values that still reach the target from here, and pull it back one
instruction at a time:

    pre(S)  =  ( op^-1(S) inside the guard )  union  ( S outside the guard )
                \____ the instruction fired _/        \____ it was skipped __/

    guard region, tested on the value BEFORE the instruction
      if acc < Y   ->  (-inf, Y-1]
      if acc > Y   ->  [Y+1, +inf)

    op^-1
      Add(x):      v = a + x  ->  a = v - x    translate by -x
      Reverse(x):  v = x - a  ->  a = x - v    reflect, which flips the span

Start from `{2026}`, walk the 174 instructions in reverse, and the answer is the
total integer count of the resulting span set. Each step adds at most one
boundary per span; the real input peaks at **62,342 spans**, and the whole run
takes ~9ms.

    result (real input)
    135,267,916,605,056 location IDs in 62,342 spans
    span of the set   -78,011,799,954,348 .. 76,687,302,436,901
    density 87.4%     span widths 66.5M .. 4.32e9     gaps >= 11.5M

The count exceeds 2^32, so it is `u64`, and span widths are summed in `i128`
inside `Span::count` so a wide span cannot wrap on the way.

## Verifying it

The example is the strongest check available: the statement lists all 40 of its
location IDs, so `example_part2_finds_exactly_the_published_location_ids` pins
the identities rather than the count -- a wrong set of the right size fails.

For the real input, both directions are sampled against the forward interpreter:
members must produce 2026, and **non-members must not**, which is what catches a
set that is merely too small. Gaps run to millions wide so exhaustive sweeps are
impossible, and an off-by-one at a boundary is the realistic failure, so
`membership_is_exact_at_the_span_boundaries` checks every integer within +-3 of
sampled span edges. Sampling uses a seeded LCG, so a failure is reproducible.

## Traps

- **`i32` overflows** immediately: the first real instruction adds 711,247,866
  and the second subtracts ~7.8e13. The part 2 count needs `u64`.
- **A failed guard does not stop the program.** It is a no-op; execution
  continues to the next line.
- `acc = X - acc` is a **reflection**, not a subtraction of `X`: it flips the
  sign of everything accumulated so far, so no run of instructions can be folded
  into a single constant ahead of time. Two reflections about the same point are
  the *identity* -- so that program's preimage of 100 is exactly `{100}`, not a
  range. Getting this backwards was an actual bug in a test expectation here.
- **Targets can be unreachable**, and `[]` is the right answer, not a bug.
  `acc = acc + 5 if acc > 10` maps `(-inf,10]` to itself and `[11,inf)` to
  `[16,inf)`, so nothing reaches 11..=15. Those gaps are exactly why part 2's
  answer is 87% of the span it covers rather than all of it.
- When fusing spans, merge **touching** ones (`[1,3]` with `[4,9]`) and not just
  overlapping ones, or the count stays right while every canonical-form
  assertion silently goes wrong.
- Parse strictly. Both instruction forms end in different places (`acc + X`
  prefix versus ` - acc` suffix), and a line silently skipped as unrecognised
  gives a plausible wrong answer; `parse` panics with the offending line instead.
