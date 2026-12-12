# Day 12

https://adventofcode.com/2026/day/12

| part | answer | notes |
| ---- | ------ | ----- |
| 1    |        | hierarchical port summaries, 9 levels, 44ms |
| 2    |        | no second puzzle on the last day; the star is free |

The workshop is a space-warped fractal. 36 room types, each with a 19x19
`recursive` diagram (a grid of room names) and a 19x19 `mundane` diagram (a grid
of walls and floors). Start from one recursive deployment of room `T`, expand
eight times, then deploy every room mundane.

    names after k expansions   19^(k+1) per side
    final map                  19^10 = 6,131,066,257,801 per side
                               3.8e25 cells

So the map is never built. What makes that possible is one property of the
input, asserted at parse time:

    every mundane room has exactly ONE opening per side,
    at the exact centre (index 9 of 19)

## Collapsing cells to rooms

The final map is a perfectly aligned tiling of 19x19 mundane rooms. Since every
opening sits at its wall's centre, two neighbouring rooms always meet opening to
opening:

    room A          room B
    .........#      #.........     A's east opening and B's west opening
    ........(.)    (.)........     are adjacent cells: one step between
    .........#      #.........     any two neighbouring rooms

The cell grid can therefore be discarded entirely. Each room becomes a node with
four **ports** -- the N/E/S/W wall centres -- with port-to-port costs from one
19x19 flood fill per room type, plus 1 step per wall crossing. This loses
nothing: those openings are the only way in or out of a room.

That leaves a grid of 19^9 = 322,687,697,779 rooms per side. Still far too many.

## The hierarchy

A level-1 block is 19x19 rooms; level *k*+1 is 19x19 level-*k* blocks; the whole
map is level 9 of room `T`. Each block type carries only:

    port[4][4]    steps between its own side-centre ports, staying inside
    left_in[4]    from any opening on its left edge  -> each centre port
    right_out[4]  from each centre port -> any opening on its right edge
    across        from any left-edge opening to any right-edge opening

Lifting one level: lay out the 19x19 children, wire each child's four ports with
its own `port` matrix, join neighbouring children centre to centre at cost 1,
then run Dijkstra from the parent's four centre ports. 1444 nodes, 36 types,
9 levels.

`left_in` / `right_out` exist because the puzzle starts on *any* empty space in
the leftmost column, which is the west port of each of the 19^9 leftmost rooms,
not a single centre. A virtual source joined to the left-column children (and a
sink from the right-column ones) collects that set in one Dijkstra run. The
answer is `across` at level 9.

## Why centre-to-centre wiring is exact

This is the one real risk in the method. A level-*k* block's side physically
carries 19^k openings, but the composition only joins siblings at the single
shared centre -- which in general would make the result an **upper bound**.

It is exact because of a structural property of this input:

    every NON-CENTRE boundary opening of a block is a dead end:
    a path entering one cannot reach any other boundary opening

so no path can ever cut a corner through one. It holds because the rooms are
riddled with pockets -- 33 of the 36 types have a wall opening leading into a
cul-de-sac that touches no other wall (room `m`'s north opening is one) -- and
blocks inherit the property.

Checking it costs one flood fill per non-centre boundary opening, which is
nothing next to the Dijkstra runs, so `compose` **asserts** it at every level
rather than assuming it: 23,328 openings checked, all dead ends. If a future
input broke the property the solver would abort instead of quietly returning a
number that is too large.

## Verifying it

The hierarchy is checked against an exhaustive reference model that lays out
every room individually and permits *every* crossing between neighbours, so it
cannot share the centre-only assumption:

    example, depths 0..3   hierarchy == exhaustive model
    real input, depths 0,1 hierarchy == exhaustive model

Depth 1 is the first level where centre-only wiring could have lost a shortcut,
which makes the real-input case the test that earns the whole method. The
statement's own published figures pin the ends of the ladder: 40 steps for the
25x25 map at depth 0, and 19,472,200 at depth 8.

The real answer gets a non-leaking shape check instead of a hardcoded value:
each expansion widens the map by 19 while multiplying the walk by a steady
~30.08, so a composition bug that dropped or repeated a level shows up as a
ratio outside 29..31.

Worth noting the example is *not* representative. Its cost-to-width ratio
converges to ~2, while the real input's grows by ~1.585 per level to 132.9 at
depth 8 -- the real maze forces heavy detours. Agreement on the example alone
would not have justified trusting the method here.

## Traps

- **The answer needs `u64`**: 8.1e14, about 190,000x past `u32`.
- A single room is **not** internally connected. Most types have port pairs with
  no route between them inside the room; `INF` entries in a `port` matrix are
  the normal case, not a parsing bug, and arithmetic on them must saturate.
- The start set is the leftmost *column* of the map, not the block's west centre
  port. Using `port[WEST][EAST]` instead of `across` answers a different, longer
  question, since it forces entry at one specific opening.
- `k` expansions leave 19^(k+1) rooms per side, so the single mundane room is
  composed **k+1** times. Composing k times silently answers for a map 19x
  smaller -- and still looks plausible.
- Diagram side lengths must be odd, or "the centre of a wall" is meaningless.
  Parsing asserts this along with squareness and that every deployed name is
  defined.
