# Day 3: Foggy Forest

https://adventofcode.com/2026/day/3

| part | answer | notes |
| ---- | ------ | ----- |
| 1    |        | grid-aligned squares; a row pair fixes the side, O(h^2 * w) |
| 2    |        | any rotation; tree pairs as edges, canonical quadrant, O(t^2) |

Part 2 counts each square once by keeping only the edge vector in the quadrant
`dc > 0 && dr >= 0` — exactly one of a vector's four rotations lands there.
