# Day 6

https://adventofcode.com/2026/day/6

| part | answer | notes |
| ---- | ------ | ----- |
| 1    |        | graph centre of a scrambled 41x41 grid, two BFS |
| 2    |        | orientation pinned by three anchor lights, 8 symmetries searched |

## The shape is the puzzle

The manual is an edge list for a graph that happens to be isomorphic to a
square grid, with the IDs scrambled and the geometry thrown away. Nothing
states the dimensions or the layout; both come back from connectivity alone.

The real input is 1570 lines holding 1681 lights, so `41 x 41`, and 41 being
odd is what makes "exactly in the middle" well defined.

Two parsing traps:

- **IDs are sparse.** They run `1..=2026` with only 1681 used, so lights are
  interned into dense indices rather than indexed by ID.
- **Lines do not enumerate the lights.** 111 lights never head a line and
  appear only inside someone else's neighbour list, so the node set cannot be
  read off the left-hand sides. Wires are undirected and written once, from
  whichever end, so adjacency is inserted both ways and then deduplicated in
  case the manual says both.

## Recovering the layout from two sweeps

Pick a corner (degree 2) as `origin`, then the corner `side - 1` away as
`across` -- that is a corner sharing a *side*. The remaining pair is diagonal
at `2(side - 1)` and pins down no axis. Grid distances are Manhattan, so with
`origin` at `(0, 0)` and `across` at `(0, span)`:

    from_origin = i + j          from_across = i + (span - j)

Adding and subtracting isolates `i` and `j`, so **two BFS runs recover every
light's coordinates**, not just the middle. Part 1 is then the light at
`(side/2, side/2)`.

The layout is only recoverable up to the grid's **eight symmetries**: which
corner becomes `(0, 0)` is an arbitrary choice of one labelling out of eight.
Anything read off these coordinates must therefore be symmetry-invariant. The
middle is, since every symmetry fixes it.

## The trap: use max, not sum

Minimising the *sum* of distances to the four corners looks like a clever
`O(V)` shortcut and is worthless. Opposite corners are `2(side - 1)` apart
through any light, so

    d(0,0) + d(n-1,n-1) = d(0,n-1) + d(n-1,0) = 2(side - 1)

and the total is the same constant for **every** light in the grid -- 160 here,
8 in the example. It would silently return an arbitrary light. The working
version of that idea is *eccentricity*: `max(i, n-1-i) + max(j, n-1-j)` is
uniquely smallest at the middle for odd `side`, where it equals `side - 1`.
That is the graph centre, and it needs a BFS per light rather than four.

Both derivations are kept: coordinates in the solution, eccentricity in the
tests, each checking the other.

## Validation

`check_shape` rejects a non-square light count, an even side, the wrong wire
count `2n(n-1)`, and any degree histogram that is not
`{2: 4, 3: 4(n-2), 4: (n-2)^2}`. Those are necessary but **not sufficient** --
nine lights in a ring pass the count check and are not a grid.

The actual proof is the bijection in `coordinates`: every light claims one
cell, no cell twice, no cell empty. 1681 lights landing on 1681 distinct cells
with no gaps does not happen by accident. The cheap counts fail fast; the
bijection is the guarantee. `distances` separately asserts every light was
reached, so a disconnected manual panics instead of reconstructing a fragment.

`synthetic(side)` builds a manual at any size with sparse scrambled IDs,
shuffled lines and each wire written from a random end, returning it alongside
the true layout so tests can check any light, not just the centre. Running it
at sides 3, 5, 7 and 41 covers the real scale, which the 3x3 example cannot,
without depending on the gitignored `input.txt`.

## Part 2: pinning the orientation

Part 2 is the ambiguity above, handed back as the puzzle. Three anchor lights
are given absolute coordinates, which selects one labelling out of the eight.
The anchors also sit well outside `0..side`, so the transform is a symmetry
*and* a translation.

The eight symmetries are the signed permutation matrices, so the search is:

    for m in SYMMETRIES {
        shift = target - m * relative[first anchor]
        if every anchor lands on its target { this is the orientation }
    }

Exactly one fits, on the example and on the real input, and `orient` asserts
that rather than taking the first match. Ambiguous anchors therefore fail
loudly: one anchor alone fixes the translation but leaves all eight symmetries
fitting, and three *collinear* anchors are fixed by a reflection in their own
line, so two orientations fit. Both are tested.

### A cross-check that does not work

Verifying the answer by matching light 2026's wire distance to each anchor
against the Manhattan distance from the candidate coordinate looks like an
independent confirmation. The distances do match exactly (38, 9, 42), but
**ten lights share that distance triple**: Manhattan balls are diamonds, and
three diamonds do not trilaterate to a unique point the way three circles do.
It is a necessary condition, not a sufficient one.

What does work is labelling-independence. Reconstruct from all eight
`(corner, adjacent corner)` starting pairs, orient each against the anchors,
and require one placement. That tests the claim that the arbitrary corner
choice cannot leak into the answer, rather than asserting it in a comment.

Two more invariants worth having:

- **Isometry.** Wire distance between any two lights must equal the Manhattan
  distance between their final coordinates, checked over all pairs.
- **Whole-layout, at scale.** A synthetic 41x41 grid with known ground truth,
  rotated a quarter turn and translated, with three lights given as anchors:
  all 1681 lights must land exactly where that transform says. This is the
  test that would catch a wrong symmetry matrix.
