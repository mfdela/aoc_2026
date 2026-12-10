# Day 9

https://adventofcode.com/2026/day/9

| part | answer | notes |
| ---- | ------ | ----- |
| 1    |        | local edge propagation only, linear, leaves 2027 tiles damaged |
| 2    |        | fill all damage as one closed loop, union-find short-loop prune |

A 140x140 board of circuit traces. Each tile is either an obstruction (`#`), a
given piece of trace (`|-LJ7F`), or damaged (`.`). Every trace tile connects to
exactly **two** of its four orthogonal neighbours, and connections are mutual.

    tile   connects
    |      up, down
    -      left, right
    L      up, right
    J      up, left
    7      down, left
    F      down, right

Repair time for a tile is its shape cost times a position factor:

    factor(row, col) = (row + 1) + 1000 * (col + 1)

    cost:  | 1    - 2    L 3    J 4    7 5    F 6

The real board: 19,600 tiles = 574 obstructions + 5,782 given + 13,244 damaged.
Totals run to ~8.8e9, so **`u64` throughout** -- an `i32` silently wraps.

## The reframing that makes both parts easy

Don't reason about glyphs, reason about **edges**. Give every tile four edge
variables (up/down/left/right), each `Unknown`, `Live` or `Dead`. Then:

- a given glyph pins all four of its edges at once
- the board border and every obstruction force `Dead`
- "connections are mutual" means an edge is **shared**: tile A's `Down` and the
  tile below's `Up` are the same variable, so writing one writes the other
- "exactly two connections" becomes a count over four variables

`Shape::dirs()` is the single source of truth for the glyph <-> direction-pair
mapping, and `from_dirs` *searches* it rather than restating it, so the two
halves of the bijection cannot drift apart. A test asserts all six pairs are
distinct and round-trip.

## Part 1: local propagation only

Two rules, applied to a tile until nothing changes:

    live == 2            -> every Unknown edge becomes Dead
    live + unknown == 2  -> every Unknown edge becomes Live

Writing an edge may re-constrain the neighbour sharing it, so this is a
worklist: push a tile when one of its edges changes. Each edge leaves `Unknown`
at most once, so the whole thing is linear -- ~1ms over 19,026 trace tiles.
Score only the tiles that ended up decided.

### The spec trap: "as many as you can" means *locally*

After propagation the real board still has **2,027 undecided tiles** in 228
independent regions. Brute-forcing every valid completion of those regions
shows that **291 of them are actually identical in every completion** -- they
are globally forced, just not by any per-tile count. They are pinned by
counting and parity arguments across a whole region.

So which does the puzzle want? The 10x10 example settles it: it has 8 such
globally-forced tiles, and the published expected output **still shows them as
damaged**. Part 1 is strictly local propagation. This is pinned by a test
(`leftover_tiles_are_locally_undecidable_though_some_are_globally_forced`) that
brute-forces the example and asserts exactly that discrepancy, so the
distinction can't be silently "fixed" later.

## Part 2: fill everything, as one single closed loop

Now every damaged tile must be filled, with the whole board forming **one**
closed loop. Different problem class: part 1 was arc-consistency, this is a
Hamiltonian-cycle choice on the grid.

Naively it's hopeless. Part 1's fixpoint leaves 228 regions with 2..320 valid
completions each:

    product of all regions' choices  ~  10^134

Three things collapse it.

**1. Reuse part 1.** Start from the propagation fixpoint, so only 2,027 tiles
are still free.

**2. Regions are independent for the degree rule.** An `Unknown` edge always
has `Unknown` on *both* ends, so it never crosses a region boundary. Each
region's completions can therefore be enumerated once, in isolation
(`component_completions`), instead of branching edge-by-edge globally.

**3. The only global coupling is connectivity.** Any assignment where every
tile has degree 2 is a disjoint union of cycles; the puzzle wants exactly one.
Union-find over the tiles, tracking each set's `size` and its summed degree,
makes a finished cycle detectable in O(1):

    a set is a closed cycle  <=>  sum_degree == 2 * size

which gives the one prune that does all the work:

> a set of tiles may close into a cycle only if that cycle is the whole board.

Backtracking needs the union-find to *undo*, so it keeps an explicit log of
every degree bump and every union, and `find` deliberately skips path
compression -- rollback has to be exact, and union-by-size already keeps the
trees shallow.

Result: the search settles in a few thousand nodes. ~12ms for both parts.

### The completion is unique

Searching for a *second* single-loop filling finds none -- on both examples and
on the real board. The single-loop requirement pins the board completely, which
is why part 2 needs no tie-break rule. It also retroactively settles part 1's
291 globally-forced tiles: they only looked ambiguous because part 1 asks a
deliberately weaker question.

`the_single_loop_completion_is_unique` asserts this by asking the search for up
to 3 solutions and requiring exactly 1.

## Traps

- **`i32` overflows.** Both totals exceed `i32::MAX` (part 1 by 3.7x).
- **Mirroring is not optional.** Treating a tile's four edges as private gives
  non-mutual links and a board that looks plausible but walks into walls.
- **Part 1 is not "deduce everything deducible".** 291 tiles on the real board
  are provably forced yet must stay damaged. See above.
- **Position factor is 1-indexed and column-dominant** (`1000 *` on the
  *column*, not the row). Getting this backwards still yields a large
  plausible number.
- **Premature cycles.** Without the short-loop prune the search is ~10^134 and
  never finishes; with it, milliseconds.

## Verification

Answers are deliberately absent from this repo. Instead:

- both examples checked **tile-by-tile** against the published grids, for both
  parts, rather than only comparing totals -- so a failure names the wrong tile
- an independent **cycle walk** (`walk_loop`) re-derives the loop from the
  rendered glyphs, sharing no code with the solver, and asserts it visits all
  19,026 trace tiles in one circuit
- a separate brute-force completion enumerator cross-checks that propagation
  never deduces anything false (it may deduce *less* than is knowable, never
  something wrong)
- real-board invariants asserted, not assumed: the 140x140 census, mutuality on
  every edge, degree <= 2, no given tile ever rewritten, 2,027 left undecided,
  228 regions
- both totals cross-checked against a recount taken from the rendered board
  rather than from the summing loop itself
