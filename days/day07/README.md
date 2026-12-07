# Day 7

https://adventofcode.com/2026/day/7

| part | answer | notes |
| ---- | ------ | ----- |
| 1    |        | lazy resolution of a rule graph, 24% of the input visited |
| 2    |        | the same rules as a linear system, solved exactly |

## Three rule forms, one dependency graph

    X is at 123,456          leaf     -> (123, 456)
    Y is -2,+8 from X        unary    -> X + (-2, +8)
    Z is between X and Y     binary   -> midpoint(X, Y)

Rules arrive in no particular order, so dependencies routinely appear below the
rules that use them. The real input is 775 rules over 590 names: 106 `at`,
354 `from`, 315 `between`.

Names are capitals only, which is what makes the keywords `at`, `from`,
`between` and `and` safe to split on -- no name can be mistaken for one. They
run 1 to 6 characters, including a bare `X`, so nothing may assume a single
letter.

## Resolution has to be allowed to fail

The Elf's warning about "extra unrelated instructions" is doing more work than
it looks. In the real input:

- **275 names are referenced but never defined.** 364 of the 590 names, 62% of
  the document, cannot be resolved at all.
- The published example telegraphs this with `G is +0,-0 from H` and no rule
  for `H` anywhere. A resolver that panics or unwraps on a missing name dies on
  the example.

So `locate` returns `Option<Point>`, and an unresolvable name is an ordinary
answer rather than an error.

## The duplicate-rule trap

**185 of the 775 rules restate a name that already has one.** 177 names carry
two or three rules. `HashMap::insert` silently overwrites, and which rule
survives changes how much of the document resolves:

| rules kept per name | names resolved |
| ------------------- | -------------- |
| first only          | 203            |
| last only           | 206            |
| all                 | 226            |

Hence `Vec<Rule>` per name, trying each until one succeeds. The redundancy is
*consistent* -- across all 226 resolvable names there is **not one conflict**,
so the duplicates are alternative routes to the same place, never
contradictions. That is worth knowing but not worth relying on, so the first
rule that resolves wins and the rest are skipped.

## Following the rules beats resolving the document

Two approaches, both implemented:

- **Lazy, from the target.** Recurse from `SHOVEL`, memoise, return `None` at a
  dead end. Visits **139 names, 24% of the input**, and never touches the
  unresolvable majority.
- **Whole-document fixpoint.** Repeatedly fire every rule whose dependencies
  are known until nothing changes. 12 passes, no recursion, resolves 226 names.

The lazy one ships -- it is a direct transcription of "following the
instructions as necessary", does a quarter of the work, and cannot be derailed
by the junk because it never reads it. The fixpoint stays in the tests as an
**independent derivation**: it shares no code with `locate`, has no recursion
and no cycle handling, yet must agree with it on every name.

### Two details the lazy version has to get right

**Cache successes only.** A failure caused by hitting a name already on the
current path is a property of *that path*, not of the name. Caching it would
wrongly condemn a name whose second rule resolves fine. There is a test for
exactly this: a circular first rule followed by a working `at`.

**Look up the rules before marking a name open.** Doing it the other way round
lets the "no rules at all" early return skip the matching pop, leaking the name
onto the open set. Harmless here by luck -- a name with no rules never resolves
either way -- but it is the kind of imbalance that stops being harmless the
moment the open set is consulted for anything else.

The real input has **no cycles at all**, and `SHOVEL`'s cone is clean: 139
names, every one resolvable, not one of them carrying a duplicate rule. All the
nastiness sits outside the part that matters.

## Exact midpoints

`between` is *exactly* halfway, so an odd coordinate sum describes a location
that does not exist. `midpoint` asserts both sums are even instead of rounding
and inventing one. No reachable `between` rule in the real input trips it.

## The depth cap, and why it is 1000

`locate` recurses, and a stack overflow is a `SIGABRT` with no message and no
indication of which input caused it -- strictly worse than a panic. So depth is
capped, using the open set's own length as the counter.

Choosing the cap needed measurement, and the first guess was wrong. A
simplified stand-in for `locate` suggested ~226 byte frames and a cliff near
9,300, so the cap went in at 5,000. The cap test promptly overflowed. Measuring
the **real** function, lifted verbatim into a harness on the same 2 MiB stack a
test thread gets:

    stack per frame   ~386 bytes   (the proxy was out by 1.7x)
    overflow at       ~5,450 frames
    cap               1,000        -> under 400 KiB, a 5x margin

The real input's longest chain is **22**, so the cap is 45x what the puzzle
needs. Lesson: do not estimate a frame size from a simplified copy of the
function, because the copy is simpler in exactly the way that matters.

Both edges are tested -- `MAX_DEPTH - 1` must resolve, `MAX_DEPTH + 100` must
panic with a message naming the offending location.

## Validation

`synthetic(n)` plants a chain of `n` locations with a known answer for every
one, alternating `from` and `between`, shuffling the rules, and sprinkling in
dead-end duplicate rules that resolution must fall through without changing any
result. Run at 2, 3, 50 and 600 locations, it reaches the real input's scale and
awkwardness, which an eight-line example cannot, and needs no `input.txt` --
which is gitignored.

The example is checked location by location rather than only on its total: the
puzzle spells out every intermediate, and a wrong total tells you only that
*something* is wrong while named intermediates tell you which step.

## Part 2: the X is never defined

Part 2 asks for "the coordinates of the X". There is no location named `X` with
a rule of its own. `X` appears **exactly once in the whole input**, as a
*reference* inside another location's rule:

    HFMTW is between RDJ and CM
    HFMTW is between X and CM

Neither `HFMTW` nor `CM` is resolvable, and neither ever becomes so. But both
rules describe the same point, so subtracting one from the other cancels `CM`
and leaves `X = RDJ`.

That is the whole difficulty. Part 1's resolver only ever pushes known values
downhill, evaluating a name from its own rules. Here the information comes from
*eliminating between two rules*, which no amount of propagation reaches. A test
pins this: `locate` must return `None` for the X even on a document where the
solver finds it, so part 2 cannot quietly become dead weight.

### Two dead ends first

- **Bidirectional propagation.** Run every rule backwards as well
  (`A is d from B` gives `B = A - d`; `A is between B and C` gives
  `B = 2A - C`). 226 names becomes 315, zero conflicts. The X stays unreachable.
- **Weighted union-find over differences.** Each name carries an offset to its
  component root; `at` rules fold in as a virtual origin node, which is
  essential -- keeping absolute anchors *outside* the difference system
  silently breaks any `between` whose two ends are anchored in different
  components. 316 names. Still no X, because pairwise difference constraints
  only fire within a single rule and this cancellation spans two.

### What works

Read every rule as a linear equation and solve the system exactly:

    A is at p             ->   A         = p
    A is d from B         ->   A - B     = d
    A is between B and C  ->  2A - B - C = 0

Gauss-Jordan over rationals, two right-hand sides at once since x and y share
the coefficient matrix. The system is 775 equations over 865 names and is
globally **underdetermined** -- plenty of names are only ever fixed relative to
each other -- so the solver returns the subset that comes out uniquely
determined: 608 names, including both the X and `SHOVEL`.

Rationals, not integers: a `between` halves a coordinate. Four names land on
half-coordinates, exactly the odd-sum midpoints part 1's assertion rejects as
impossible, and they are dropped rather than rounded. The X does not depend on
any of them.

**Always pivot on the sparsest remaining equation.** With that rule these
equations produce *no fill-in at all* -- rows never exceed three terms and
denominators never exceed 2 -- so the solve is linear in practice and runs in
~4.5 ms. Pivoting naively would turn a sparse system into a dense one.

### The chain that pins the X

Every step is a cancellation, not an evaluation:

    VSPWBT is between PGG and QCG     two rules, one point
    VSPWBT is between FTH and DFGK    -> FTH = 2*VSPWBT - DFGK
    RDJ is -1,-262 from FTH
    RRP is -1,-262 from FTH           same offset, so RRP = RDJ
    HFMTW's two rules                 -> X = RDJ

### Why it is trustworthy

The answer cannot be checked against an example -- the published example has no
X in it -- so the confidence is internal:

- **`SHOVEL` comes out of the solver too**, matching part 1's confirmed answer
  via completely separate machinery. Part 2 re-derives part 1 for free.
- **Four independent pivot orderings** (sparsest plus three randomised) agree
  on all 608 determined values.
- **Residual check:** all 514 rules whose names are fully placed hold exactly,
  zero violations.
- The X lands on exact integers and matches the hand-derived chain above,
  independently of the elimination.

One trap worth recording: an early check reported `X == RDJ == RRP: True` while
all three were `None`. A vacuous comparison between unknowns looks like
confirmation. Assert that a thing is *placed* before comparing it to anything.
