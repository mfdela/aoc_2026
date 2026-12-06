//! Advent of Code 2026 - Day 6
//! https://adventofcode.com/2026/day/6

use std::collections::{HashMap, VecDeque};

/// The lighting grid, recovered from the manual as a graph.
///
/// The manual never states the dimensions or the layout: both are recovered
/// from connectivity alone. IDs are sparse (the real input uses 1681 of the
/// numbers in `1..=2026`), so nodes are interned to dense indices and
/// `ids[index]` maps back.
struct Grid {
    /// Light ID of each node index.
    ids: Vec<u32>,
    /// Node index of each light ID, the inverse of `ids`.
    index: HashMap<u32, usize>,
    /// Neighbouring node indices, deduplicated.
    adj: Vec<Vec<usize>>,
    /// The grid is `side * side` lights.
    side: usize,
}

/// A coordinate in the oriented grid.
///
/// Part 2's anchors sit well outside `0..side`, so the finished layout is
/// translated as well as rotated: signed and unbounded.
type Point = (i64, i64);

/// The eight symmetries of a square, as signed permutation matrices:
/// `(i, j)` maps to `(a*i + b*j, c*i + d*j)` for `[a, b, c, d]`.
const SYMMETRIES: [[i64; 4]; 8] = [
    [1, 0, 0, 1],
    [-1, 0, 0, 1],
    [1, 0, 0, -1],
    [-1, 0, 0, -1],
    [0, 1, 1, 0],
    [0, -1, 1, 0],
    [0, 1, -1, 0],
    [0, -1, -1, 0],
];

fn turn(m: [i64; 4], (i, j): Point) -> Point {
    (m[0] * i + m[1] * j, m[2] * i + m[3] * j)
}

/// One light ID.
fn id(s: &str) -> u32 {
    let s = s.trim();
    assert!(
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()),
        "light id is not a number: {s:?}"
    );
    s.parse().expect("id fits in u32")
}

/// Index of `id`, interning it on first sight.
fn intern(id: u32, index: &mut HashMap<u32, usize>, ids: &mut Vec<u32>) -> usize {
    *index.entry(id).or_insert_with(|| {
        ids.push(id);
        ids.len() - 1
    })
}

/// The manual: one line per light, `ID-NEIGHBOUR,NEIGHBOUR,...`.
///
/// Connections are undirected and each is written once, from whichever end
/// the manual felt like. A light can also appear only as someone else's
/// neighbour and never head a line (111 of them do in the real input), so the
/// node set cannot be read off the left-hand sides.
fn parse(input: &str) -> Grid {
    let mut index = HashMap::new();
    let mut ids = Vec::new();
    let mut edges = Vec::new();

    for line in aoc::lines(input) {
        if line.trim().is_empty() {
            continue;
        }
        // IDs are unsigned, so the first '-' can only be the separator.
        let (head, tail) = line
            .split_once('-')
            .unwrap_or_else(|| panic!("line has no '-': {line:?}"));
        let a = intern(id(head), &mut index, &mut ids);
        assert!(!tail.trim().is_empty(), "light has no neighbours: {line:?}");
        for field in tail.split(',') {
            let b = intern(id(field), &mut index, &mut ids);
            assert!(a != b, "light {} is wired to itself", ids[a]);
            edges.push((a, b));
        }
    }

    let mut adj = vec![Vec::new(); ids.len()];
    for (a, b) in edges {
        adj[a].push(b);
        adj[b].push(a);
    }
    // `a-b` and `b-a` are the same wire, and nothing stops the manual from
    // saying both.
    for neighbours in &mut adj {
        neighbours.sort_unstable();
        neighbours.dedup();
    }

    let grid = Grid {
        side: square_side(ids.len()),
        ids,
        index,
        adj,
    };
    grid.check_shape();
    grid
}

/// Side length of a square holding `nodes` lights.
fn square_side(nodes: usize) -> usize {
    let side = (1..).find(|s| s * s >= nodes).expect("nodes is finite");
    assert_eq!(side * side, nodes, "{nodes} lights do not form a square");
    side
}

impl Grid {
    /// Reject anything that is not a square grid graph before trusting the
    /// reconstruction below.
    ///
    /// These counts are necessary but not sufficient; the proof that the
    /// manual really describes a grid is the bijection in `coordinates`.
    /// Checking them first turns a wrong answer into a loud failure cheaply.
    fn check_shape(&self) {
        let n = self.side;
        assert!(n >= 3, "a {n}x{n} grid has no interior");
        assert_eq!(n % 2, 1, "a {n}x{n} grid has no single middle light");

        let wires: usize = self.adj.iter().map(Vec::len).sum::<usize>() / 2;
        assert_eq!(wires, 2 * n * (n - 1), "wrong number of wires for {n}x{n}");

        let mut degrees = [0usize; 5];
        for (v, neighbours) in self.adj.iter().enumerate() {
            let d = neighbours.len();
            assert!(d <= 4, "light {} has {d} wires", self.ids[v]);
            degrees[d] += 1;
        }
        // 4 corners, 4(n-2) along the sides, (n-2)^2 in the interior.
        assert_eq!(
            [degrees[2], degrees[3], degrees[4]],
            [4, 4 * (n - 2), (n - 2) * (n - 2)],
            "wire counts are not a {n}x{n} grid's"
        );
        assert_eq!(degrees[0] + degrees[1], 0, "some light has under two wires");
    }

    /// Breadth-first distance from `src` to every light, counted in wires.
    fn distances(&self, src: usize) -> Vec<u32> {
        let mut dist = vec![u32::MAX; self.adj.len()];
        dist[src] = 0;
        let mut queue = VecDeque::from([src]);
        while let Some(v) = queue.pop_front() {
            for &w in &self.adj[v] {
                if dist[w] == u32::MAX {
                    dist[w] = dist[v] + 1;
                    queue.push_back(w);
                }
            }
        }
        assert!(
            dist.iter().all(|&d| d != u32::MAX),
            "the lights are not all connected"
        );
        dist
    }

    /// Node indices of the four corners.
    fn corners(&self) -> Vec<usize> {
        let corners: Vec<usize> = (0..self.adj.len())
            .filter(|&v| self.adj[v].len() == 2)
            .collect();
        assert_eq!(corners.len(), 4, "a square grid has four corners");
        corners
    }

    /// `(row, column)` of every light, from two breadth-first sweeps.
    ///
    /// A grid has eight symmetries, so which corner becomes `(0, 0)` is an
    /// arbitrary choice of one labelling out of eight. Any answer read off
    /// these coordinates must therefore be symmetry-invariant -- the middle
    /// is, since every symmetry fixes it, and part 2 pins the choice outright
    /// by naming where three lights must sit.
    ///
    /// `origin` becomes `(0, 0)` and `across` becomes `(0, side - 1)`, so the
    /// two must share a side of the square.
    fn coordinates_from(&self, origin: usize, across: usize) -> Vec<(usize, usize)> {
        let span = (self.side - 1) as i64;
        let from_origin = self.distances(origin);
        assert_eq!(
            i64::from(from_origin[across]),
            span,
            "the two corners must share a side, not a diagonal"
        );
        let from_across = self.distances(across);

        // With origin at (0, 0) and across at (0, span), distances in a grid
        // are Manhattan:
        //     from_origin = i + j          from_across = i + (span - j)
        // Adding and subtracting those isolates i and j.
        let mut coords = Vec::with_capacity(self.adj.len());
        let mut filled = vec![false; self.side * self.side];
        for v in 0..self.adj.len() {
            let (a, b) = (i64::from(from_origin[v]), i64::from(from_across[v]));
            let (twice_row, twice_col) = (a + b - span, a - b + span);
            assert!(
                twice_row >= 0 && twice_col >= 0 && twice_row % 2 == 0 && twice_col % 2 == 0,
                "light {} has distances no grid cell can explain",
                self.ids[v]
            );
            let (row, col) = ((twice_row / 2) as usize, (twice_col / 2) as usize);
            assert!(
                row < self.side && col < self.side,
                "light {} lands outside the grid",
                self.ids[v]
            );
            // Every light on its own cell, and every cell used: a bijection
            // onto the square is what actually proves this is a grid.
            let cell = row * self.side + col;
            assert!(!filled[cell], "two lights land on cell ({row}, {col})");
            filled[cell] = true;
            coords.push((row, col));
        }
        assert!(filled.iter().all(|&f| f), "some grid cell has no light");
        coords
    }

    /// `coordinates_from` with an arbitrary corner pair. One of eight equally
    /// valid labellings.
    fn coordinates(&self) -> Vec<(usize, usize)> {
        let corners = self.corners();
        let origin = corners[0];
        let from_origin = self.distances(origin);
        // The remaining pair is diagonal at `2(side - 1)`, which pins no axis.
        let across = corners[1..]
            .iter()
            .copied()
            .find(|&c| from_origin[c] as usize == self.side - 1)
            .expect("each corner shares a side with two others");
        self.coordinates_from(origin, across)
    }

    /// Node index of a light ID.
    fn index_of(&self, id: u32) -> usize {
        *self
            .index
            .get(&id)
            .unwrap_or_else(|| panic!("no light has id {id}"))
    }

    /// Absolute coordinates of every light, in the one orientation placing
    /// each anchor light at its stated coordinate.
    ///
    /// `relative` is any labelling from `coordinates_from`; the search over
    /// all eight symmetries plus a translation means the answer does not
    /// depend on which one. Exactly one orientation may fit: anchors that
    /// leave two fitting (too few, or degenerate ones such as three collinear
    /// lights) are rejected rather than resolved arbitrarily.
    fn orient(&self, relative: &[(usize, usize)], anchors: &[(u32, Point)]) -> Vec<Point> {
        let &(first, target) = anchors.first().expect("no anchors to orient by");
        let cell = |v: usize| (relative[v].0 as i64, relative[v].1 as i64);

        let mut oriented = None;
        for m in SYMMETRIES {
            // Pin the translation with one anchor, then test them all.
            let base = turn(m, cell(self.index_of(first)));
            let shift = (target.0 - base.0, target.1 - base.1);
            let place = |v: usize| {
                let p = turn(m, cell(v));
                (p.0 + shift.0, p.1 + shift.1)
            };
            if anchors
                .iter()
                .all(|&(id, want)| place(self.index_of(id)) == want)
            {
                assert!(
                    oriented.is_none(),
                    "the anchors do not pin down one orientation"
                );
                oriented = Some((0..self.adj.len()).map(place).collect());
            }
        }
        oriented.expect("no orientation puts the anchor lights where they belong")
    }

    /// ID of the light exactly in the middle.
    fn middle(&self) -> u32 {
        // `side` is odd, so this is the exact centre in both axes.
        let mid = self.side / 2;
        let at = self
            .coordinates()
            .iter()
            .position(|&cell| cell == (mid, mid))
            .expect("the bijection covers every cell");
        self.ids[at]
    }
}

fn part1(input: &str) -> impl std::fmt::Display {
    parse(input).middle()
}

/// Part 2 fixes the orientation by naming where three lights must sit.
const ANCHORS: [(u32, Point); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

/// Where light `query` ends up once the anchors are honoured, as `x,y`.
fn locate(input: &str, anchors: &[(u32, Point)], query: u32) -> String {
    let grid = parse(input);
    let placed = grid.orient(&grid.coordinates(), anchors);
    let (x, y) = placed[grid.index_of(query)];
    format!("{x},{y}")
}

fn part2(input: &str) -> impl std::fmt::Display {
    locate(input, &ANCHORS, 2026)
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

    /// Unfolds into
    ///     4--9--2
    ///     |  |  |
    ///     1--6--5
    ///     |  |  |
    ///     3--8--7
    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE).to_string(), "6");
    }

    #[test]
    fn example_is_a_three_by_three_grid() {
        let grid = parse(EXAMPLE);
        assert_eq!(grid.side, 3);
        assert_eq!(grid.ids.len(), 9);
        let mut ids = grid.ids.clone();
        ids.sort_unstable();
        assert_eq!(ids, (1..=9).collect::<Vec<u32>>());
    }

    #[test]
    fn a_light_mentioned_only_as_a_neighbour_still_exists() {
        // The example never starts a line with 2, 4 or 7, and all three are
        // corners of the finished grid.
        let grid = parse(EXAMPLE);
        for id in [2, 4, 7] {
            assert!(grid.ids.contains(&id), "{id} went missing");
        }
    }

    #[test]
    fn example_corners_and_edges() {
        // Symmetry-invariant facts, so they hold whichever of the eight
        // labellings the reconstruction happens to pick.
        let grid = parse(EXAMPLE);
        let by_degree = |d: usize| {
            let mut v: Vec<u32> = (0..grid.ids.len())
                .filter(|&i| grid.adj[i].len() == d)
                .map(|i| grid.ids[i])
                .collect();
            v.sort_unstable();
            v
        };
        assert_eq!(by_degree(2), [2, 3, 4, 7], "corners");
        assert_eq!(by_degree(3), [1, 5, 8, 9], "side midpoints");
        assert_eq!(by_degree(4), [6], "the middle");
    }

    #[test]
    fn coordinates_are_a_bijection_onto_the_square() {
        let grid = parse(EXAMPLE);
        let mut coords = grid.coordinates();
        coords.sort_unstable();
        let every_cell: Vec<(usize, usize)> =
            (0..3).flat_map(|i| (0..3).map(move |j| (i, j))).collect();
        assert_eq!(coords, every_cell);
    }

    #[test]
    fn reversed_and_duplicated_wires_are_the_same_wire() {
        // The same grid, but with wires written from both ends and some twice.
        let doubled = "7-8\n8-7\n6-9,8,9\n1-4,6\n4-1\n5-7,6,2\n9-2,4\n2-9\n3-1\n8-3\n3-8";
        assert_eq!(part1(doubled).to_string(), "6");
    }

    #[test]
    fn line_and_neighbour_order_do_not_matter() {
        // The same nine lights and twelve wires, regrouped completely.
        let regrouped = "2-9,5\n8-3,7\n6-1,5,9,8\n4-1,9\n3-1\n7-5";
        assert_eq!(part1(regrouped).to_string(), "6");
    }

    /// Build an `n x n` grid manual with scrambled sparse IDs and shuffled
    /// lines, returning it alongside the true layout: `layout[i * side + j]`
    /// is the ID of the light at `(i, j)`.
    ///
    /// This reaches the real 41x41 scale, which the 3x3 example cannot.
    fn synthetic(side: usize) -> (String, Vec<u32>) {
        let n = side * side;
        // Sparse ids, like the real input: odd numbers only, shuffled by a
        // small deterministic LCG so the test is reproducible.
        let mut ids: Vec<u32> = (0..n).map(|k| (2 * k + 1) as u32).collect();
        let mut state = 0x2026_u64;
        let mut next = move || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            (state >> 33) as usize
        };
        for i in (1..n).rev() {
            ids.swap(i, next() % (i + 1));
        }

        // One line per cell, listing only the right and down neighbours, so
        // each wire is written exactly once.
        let mut lines: Vec<String> = Vec::new();
        for i in 0..side {
            for j in 0..side {
                let mut neighbours = Vec::new();
                if j + 1 < side {
                    neighbours.push(ids[i * side + j + 1].to_string());
                }
                if i + 1 < side {
                    neighbours.push(ids[(i + 1) * side + j].to_string());
                }
                if !neighbours.is_empty() {
                    lines.push(format!("{}-{}", ids[i * side + j], neighbours.join(",")));
                }
            }
        }
        for i in (1..lines.len()).rev() {
            lines.swap(i, next() % (i + 1));
        }

        (lines.join("\n"), ids)
    }

    /// The ID a synthetic layout puts in the middle.
    fn centre_of(side: usize, layout: &[u32]) -> u32 {
        let mid = side / 2;
        layout[mid * side + mid]
    }

    #[test]
    fn finds_the_middle_at_several_sizes() {
        for side in [3, 5, 7, 41] {
            let (manual, layout) = synthetic(side);
            assert_eq!(
                part1(&manual).to_string(),
                centre_of(side, &layout).to_string(),
                "{side}x{side}"
            );
        }
    }

    /// The graph centre: an independent derivation that uses no coordinates.
    ///
    /// Eccentricity of `(i, j)` in an `n x n` grid is
    /// `max(i, n-1-i) + max(j, n-1-j)`, uniquely smallest at the middle when
    /// `n` is odd, where it equals `n - 1`.
    fn middle_by_eccentricity(grid: &Grid) -> u32 {
        let eccentricity = |v: usize| grid.distances(v).into_iter().max().expect("nonempty");
        let lowest = (0..grid.ids.len())
            .map(eccentricity)
            .min()
            .expect("nonempty");
        assert_eq!(lowest as usize, grid.side - 1, "eccentricity of the middle");
        let tied: Vec<usize> = (0..grid.ids.len())
            .filter(|&v| eccentricity(v) == lowest)
            .collect();
        assert_eq!(tied.len(), 1, "the middle should be the only minimum");
        grid.ids[tied[0]]
    }

    #[test]
    fn eccentricity_agrees_with_the_coordinate_reconstruction() {
        for side in [3, 5, 7, 41] {
            let (manual, layout) = synthetic(side);
            let expected = centre_of(side, &layout);
            let grid = parse(&manual);
            assert_eq!(grid.middle(), expected, "{side}x{side} by coordinates");
            assert_eq!(
                middle_by_eccentricity(&grid),
                expected,
                "{side}x{side} by eccentricity"
            );
        }
    }

    #[test]
    fn distance_to_all_four_corners_cannot_find_the_middle() {
        // A tempting O(V) shortcut that is worthless here: opposite corners
        // are `2(n-1)` apart through any light, so the sum of the four corner
        // distances is the same constant for every light in the grid.
        let grid = parse(EXAMPLE);
        let corners: Vec<usize> = (0..grid.ids.len())
            .filter(|&v| grid.adj[v].len() == 2)
            .collect();
        let from_corners: Vec<Vec<u32>> = corners.iter().map(|&c| grid.distances(c)).collect();
        let sums: Vec<u32> = (0..grid.ids.len())
            .map(|v| from_corners.iter().map(|d| d[v]).sum())
            .collect();
        assert!(
            sums.windows(2).all(|w| w[0] == w[1]),
            "expected one constant, got {sums:?}"
        );
    }

    #[test]
    #[should_panic(expected = "do not form a square")]
    fn rejects_a_non_square_light_count() {
        // Three lights: not a square number, so there is no square to lay out.
        let _ = parse("1-2\n2-3");
    }

    #[test]
    #[should_panic(expected = "no single middle light")]
    fn rejects_an_even_sided_grid() {
        // A 4x4 grid: a well formed grid, but it has four middle lights.
        let (manual, _) = synthetic(4);
        let _ = parse(&manual);
    }

    /// The example's own part 2 anchors, which the puzzle states put light 7
    /// at 12,22.
    const EXAMPLE_ANCHORS: [(u32, Point); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

    #[test]
    fn example_part2() {
        assert_eq!(locate(EXAMPLE, &EXAMPLE_ANCHORS, 7), "12,22");
    }

    #[test]
    fn every_corner_labelling_gives_the_same_placement() {
        // The reconstruction picks one of eight labellings arbitrarily, so
        // the orientation search has to undo that choice. Run all eight
        // (corner, adjacent corner) pairs and demand one answer.
        let grid = parse(EXAMPLE);
        let corners = grid.corners();
        let mut seen = Vec::new();
        for &origin in &corners {
            let from_origin = grid.distances(origin);
            for &across in &corners {
                if from_origin[across] as usize != grid.side - 1 {
                    continue;
                }
                let relative = grid.coordinates_from(origin, across);
                let placed = grid.orient(&relative, &EXAMPLE_ANCHORS);
                seen.push(placed[grid.index_of(7)]);
            }
        }
        assert_eq!(seen.len(), 8, "four corners, two side-sharing each");
        assert!(
            seen.iter().all(|&p| p == (12, 22)),
            "labelling changed the answer: {seen:?}"
        );
    }

    #[test]
    fn orienting_preserves_every_distance() {
        // The placement must be an isometry: wire distance between any two
        // lights has to equal the Manhattan distance between their final
        // coordinates. This checks the whole layout, not just the anchors.
        let grid = parse(EXAMPLE);
        let placed = grid.orient(&grid.coordinates(), &EXAMPLE_ANCHORS);
        for u in 0..grid.ids.len() {
            let wires = grid.distances(u);
            for v in 0..grid.ids.len() {
                let manhattan =
                    (placed[u].0 - placed[v].0).abs() + (placed[u].1 - placed[v].1).abs();
                assert_eq!(
                    i64::from(wires[v]),
                    manhattan,
                    "lights {} and {}",
                    grid.ids[u],
                    grid.ids[v]
                );
            }
        }
    }

    #[test]
    fn places_every_light_at_the_real_scale() {
        // Rotate the known synthetic layout by a quarter turn and shift it off
        // the origin, feed three lights as anchors, then demand that all 1681
        // lights land exactly where that transform says they should.
        let side = 41;
        let (manual, layout) = synthetic(side);
        let span = (side - 1) as i64;
        let want = |i: usize, j: usize| (j as i64 + 100, span - i as i64 + 200);

        let anchors: Vec<(u32, Point)> = [(0, 0), (0, side - 1), (side - 1, 7)]
            .iter()
            .map(|&(i, j)| (layout[i * side + j], want(i, j)))
            .collect();

        let grid = parse(&manual);
        let placed = grid.orient(&grid.coordinates(), &anchors);
        for i in 0..side {
            for j in 0..side {
                let id = layout[i * side + j];
                assert_eq!(placed[grid.index_of(id)], want(i, j), "light {id}");
            }
        }
    }

    #[test]
    #[should_panic(expected = "do not pin down one orientation")]
    fn rejects_anchors_that_leave_the_orientation_open() {
        // One anchor fixes the translation but nothing else, so all eight
        // symmetries still fit and the placement is ambiguous.
        let _ = locate(EXAMPLE, &[(1, (11, 20))], 7);
    }

    #[test]
    #[should_panic(expected = "do not pin down one orientation")]
    fn rejects_collinear_anchors() {
        // 4, 9 and 2 are a whole side of the example, so a reflection in that
        // side maps the three onto themselves and two orientations fit.
        let _ = locate(EXAMPLE, &[(4, (0, 0)), (9, (0, 1)), (2, (0, 2))], 7);
    }

    #[test]
    #[should_panic(expected = "no orientation puts the anchor lights")]
    fn rejects_anchors_no_symmetry_can_satisfy() {
        // 1 and 6 are adjacent, so no isometry puts them three apart.
        let _ = locate(EXAMPLE, &[(1, (0, 0)), (6, (0, 3)), (3, (5, 5))], 7);
    }

    #[test]
    #[should_panic(expected = "no light has id")]
    fn rejects_an_unknown_light() {
        let _ = locate(EXAMPLE, &EXAMPLE_ANCHORS, 404);
    }

    #[test]
    #[should_panic(expected = "wrong number of wires")]
    fn rejects_a_square_count_that_is_not_a_grid() {
        // Nine lights in a ring: a perfect square count, wrong shape.
        let _ = parse("1-2\n2-3\n3-4\n4-5\n5-6\n6-7\n7-8\n8-9\n9-1");
    }

    #[test]
    #[should_panic(expected = "wired to itself")]
    fn rejects_a_self_wire() {
        let _ = parse("1-1");
    }

    #[test]
    #[should_panic(expected = "has no '-'")]
    fn rejects_a_line_without_a_separator() {
        let _ = parse("1,2");
    }

    #[test]
    #[should_panic(expected = "is not a number")]
    fn rejects_a_non_numeric_id() {
        let _ = parse("1-two");
    }
}
