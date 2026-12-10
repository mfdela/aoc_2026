# Day 10

https://adventofcode.com/2026/day/10

| part | answer | notes |
| ---- | ------ | ----- |
| 1    |        | BFS per corridor + min-cost assignment; the real input makes it forced |
| 2    |        | shortest word accepted by every corridor automaton; A* on pair pattern DBs |

Five regions of icy maze. `#` crystals block, `.` is open, `@` a robot, `S` a
shelter. Get every robot onto its own shelter in the fewest instructions, per
region, then multiply the five minima. Robots may not share a tile.

    region   h    w   robots/shelters   open tiles   corridors
    0        9   33          4             124           4
    1        7   73         12             204          12
    2        9   41          5             155           5
    3       17   49          3             381           3
    4       49   97          2            2302           2

Products reach ~5e10 in part 1, so **`u64`** -- a `u32` wraps.

## The structural fact both parts stand on

The open tiles of every region split into **disjoint corridors, each holding
exactly one robot and one shelter**. That holds for all five real regions and
all three published examples
(`every_occupied_corridor_holds_one_robot_and_one_shelter` pins it). Two
consequences run through everything below:

- **Robots can never meet.** The no-collision rule is vacuous here, so no
  stepping aside, no move ordering, no deadlock.
- **A robot can never leave its corridor**, so each one is an independent little
  world whose walls are fully determined by its own tile set.

The solver asserts the weaker precondition it actually needs -- *at most one
robot per corridor* -- and panics otherwise, because with two robots in one
corridor the cost model below stops being exact (see each part).

## Part 1: one robot at a time

Instructions go to a single robot, and we choose the order, so a robot's cost is
just its maze distance. BFS from each robot gives a robot x shelter cost matrix
(`None` = unreachable), and the region total is a **min-cost assignment** over
it, solved exactly by DP over the set of shelters already taken:

    best[mask] = cheapest way to shelter the first mask.count_ones() robots
                 using exactly the shelters in mask            O(n * 2^m)

Twelve robots is ~49k steps. Taking each robot's *nearest* shelter is wrong in
general -- it double-books one (`nearest_shelter_each_is_not_the_answer`).

**But on this input the assignment does nothing.** Every robot can reach exactly
one shelter, so the pairing is forced and the optimum equals the plain sum of
distances (`the_real_assignment_is_forced` pins this too). The matching is kept
because it is the honest reading of the puzzle, which means *no test on the real
data exercises it*; it is instead checked against a brute-force backtracker
sharing no logic with it, over 400 generated matrices plus hand-built cases
where greedy provably loses.

If two robots ever shared a corridor, independent shortest paths would only be a
**lower bound** -- giving way costs moves this model does not price. Hence the
assert.

## Part 2: broadcast mode

Now one instruction moves *every* robot at once, and a robot that cannot move
stays put. Robots do not stick in shelters: told to move, they leave.

So this is no longer routing. Each corridor is a tiny **deterministic automaton**
-- states are its cells, each letter of `{U,D,L,R}` steps to the neighbour or
self-loops at a wall, the accepting state is the shelter -- and the answer is the
shortest **word accepted by all of them simultaneously**: a shortest path in
their product.

The product is hopeless to enumerate. Region 1 holds twelve 17-cell mazes:

    17^12 ~ 5.8e14 joint states

Two facts rescue it:

1. **Solutions are shallow.** Region 1's optimum over its first k mazes grows
   8, 12, 17, 17, 18 for k = 1..5, and lands at 23 for all twelve.
2. **Subsets bound the whole.** A word that shelters every robot also shelters
   any *subset* of them, so a subset's exact optimum is an **admissible** lower
   bound on the region's.

Fact 2 is the whole engine. One exact reverse BFS per pair of mazes (a pattern
database, `Pattern`) gives A* a heuristic strong enough to walk nearly straight
down: region 3 settles in ~1.3k expansions where plain BFS needed 1.7M states.
Region 1's twelve mazes are all 5x5 with the robot top-left and the shelter
bottom-right -- same box, different walls -- and resolve in a few thousand nodes
instead of 5.8e14.

Joint states pack into one `u64` (a few bits per maze; `Broadcast::new` asserts
the total fits).

### Why the answers are provably optimal

A* is exact only if the heuristic never overestimates, so the answers do not
rest on that argument alone. Each region is pinned from **both sides**, by
search-independent means:

- **upper bound** -- the solver emits a witness word; replaying it through the
  automata must land every robot in a shelter
  (`a_witness_word_of_exactly_the_reported_length_exists`)
- **lower bound** -- a subset of that region's mazes whose exact plain-BFS
  optimum already equals the reported answer
  (`a_maze_subset_proves_each_real_region_optimal`)

When the two meet, the answer is exact no matter what the heuristic claims. The
proving subsets, by region: `(0,2,3)`, `(0,4,5,6,9)`, `(1,2,3,4)`, `(0,1,2)`,
`(0,1)`. Admissibility is also checked directly on the examples
(`the_heuristic_never_overestimates`), and A* is cross-checked against plain BFS
wherever BFS can finish -- all three examples and real regions 0, 3 and 4.

## Traps

- **The examples are degenerate and so is the real input.** Every published
  distance matrix is diagonal: one reachable shelter per robot. Reproducing
  28 / 36 / 48 / 48384 validates *nothing* about the assignment. Part 1 was
  measured, not assumed.
- **`u32` wraps** on the part 1 product (~5.2e10).
- **Shelters are not absorbing** in part 2. Modelling a robot as "parked" once
  it reaches a shelter gives answers that are too small.
- **Blocked moves are self-loops, not skipped instructions.** A word's length
  counts every broadcast, including ones that move almost nobody.
- A corridor with two shelters would need an automaton with several accepting
  states; `mazes()` asserts exactly one rather than silently picking.
