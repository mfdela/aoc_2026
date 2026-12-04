//! Advent of Code 2026 - Day 3
//! https://adventofcode.com/2026/day/3

/// Tree map as a dense grid of booleans, row-major.
struct Grid {
    w: usize,
    h: usize,
    cells: Vec<bool>,
}

impl Grid {
    fn parse(input: &str) -> Grid {
        let rows: Vec<&str> = aoc::lines(input);
        assert!(!rows.is_empty(), "empty map");
        let w = rows[0].len();
        assert!(
            rows.iter().all(|r| r.len() == w),
            "ragged map: rows have differing widths"
        );
        let mut cells = Vec::with_capacity(w * rows.len());
        for r in &rows {
            for b in r.bytes() {
                match b {
                    b'#' => cells.push(true),
                    b'.' => cells.push(false),
                    other => panic!("unknown map character {:?}", other as char),
                }
            }
        }
        Grid {
            w,
            h: rows.len(),
            cells,
        }
    }

    #[inline]
    fn tree(&self, r: usize, c: usize) -> bool {
        self.cells[r * self.w + c]
    }

    /// Bounds-checked lookup on signed coordinates.
    #[inline]
    fn tree_at(&self, r: i64, c: i64) -> bool {
        r >= 0
            && c >= 0
            && (r as usize) < self.h
            && (c as usize) < self.w
            && self.tree(r as usize, c as usize)
    }

    /// Coordinates of every tree, in row-major order (ascending row, then
    /// ascending column). Callers rely on that ordering — see
    /// [`count_rotated_squares`].
    fn trees(&self) -> Vec<(i64, i64)> {
        (0..self.h)
            .flat_map(|r| (0..self.w).map(move |c| (r, c)))
            .filter(|&(r, c)| self.tree(r, c))
            .map(|(r, c)| (r as i64, c as i64))
            .collect()
    }
}

/// Number of grid-aligned squares whose four corners are all trees.
///
/// For every pair of rows `r1 < r2` the side length is fixed at `d = r2 - r1`,
/// so only the left column varies. `r2`'s range stops at `r1 + w` because a
/// square taller than the map is wide cannot fit, and `c`'s range stops at
/// `w - d`, so all four corners are in bounds by construction — which is what
/// lets `tree` skip its own bounds checks. O(h * min(w,h) * w).
fn count_squares(input: &str) -> u64 {
    let g = Grid::parse(input);
    let mut total = 0u64;
    for r1 in 0..g.h {
        for r2 in (r1 + 1)..g.h.min(r1 + g.w) {
            let d = r2 - r1;
            for c in 0..(g.w - d) {
                if g.tree(r1, c) && g.tree(r1, c + d) && g.tree(r2, c) && g.tree(r2, c + d) {
                    total += 1;
                }
            }
        }
    }
    total
}

/// Number of squares at *any* rotation whose four corners are all trees.
///
/// A square is fixed by one corner `a` and the edge vector `v = b - a`; the
/// remaining corners are `a + perp(v)` and `b + perp(v)` with
/// `perp(dr, dc) = (dc, -dr)`. Each square would be found once per corner, so
/// only the edge in the canonical quadrant `dc > 0 && dr >= 0` is counted —
/// exactly one of a vector's four rotations lies there.
///
/// `trees` is in row-major order (see [`Grid::trees`]), so taking only pairs
/// `i < j` gives `dr >= 0` for free, and `dr == 0` implies `dc > 0`. That halves
/// the pairs and leaves `dc > 0` as the only condition still worth testing.
/// Pairing trees rather than every (anchor, vector) keeps this at O(trees^2)
/// instead of O(area^2).
fn count_rotated_squares(input: &str) -> u64 {
    let g = Grid::parse(input);
    let trees = g.trees();
    let mut total = 0u64;
    for (i, &(r1, c1)) in trees.iter().enumerate() {
        for &(r2, c2) in &trees[i + 1..] {
            let (dr, dc) = (r2 - r1, c2 - c1);
            // perp(v) = (dc, -dr); dc > 0 rejects rotations already counted.
            if dc > 0 && g.tree_at(r1 + dc, c1 - dr) && g.tree_at(r2 + dc, c2 - dr) {
                total += 1;
            }
        }
    }
    total
}

fn part1(input: &str) -> impl std::fmt::Display {
    count_squares(input)
}

fn part2(input: &str) -> impl std::fmt::Display {
    count_rotated_squares(input)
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

    #[test]
    fn single_square_maps() {
        for m in [
            "#...#\n.....\n.....\n.....\n#...#",
            ".#..#\n.....\n.....\n.#..#\n.....",
            ".....\n.....\n.##..\n.##..\n.....",
            "#.###\n.##.#\n##.##\n.#.#.\n.##.#",
        ] {
            assert_eq!(count_squares(m), 1, "map:\n{m}");
        }
    }

    #[test]
    fn two_square_maps() {
        for m in [
            "#..#\n.##.\n.##.\n#..#",
            "#...#\n.....\n..#.#\n.....\n#.#.#",
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
            ".##..\n.##.#\n.....\n#.##.\n..##.",
        ] {
            assert_eq!(count_squares(m), 2, "map:\n{m}");
        }
    }

    #[test]
    fn nested_squares() {
        assert_eq!(
            count_squares("#.#.#\n.....\n#.#.#\n.....\n#.#.#"),
            5,
            "four small and one large"
        );
    }

    #[test]
    fn full_grid_counts_every_size() {
        // 5x5 of trees: sum over side s of (5-s)^2 = 16+9+4+1.
        assert_eq!(count_squares("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn degenerate_maps_have_no_squares() {
        assert_eq!(count_squares("....\n....\n....\n...."), 0);
        assert_eq!(count_squares("####"), 0, "a single row has no square");
        assert_eq!(
            count_squares("#\n#\n#\n#"),
            0,
            "a single column has no square"
        );
    }

    #[test]
    #[should_panic(expected = "unknown map character")]
    fn rejects_unknown_characters() {
        count_squares("#x\n##");
    }

    #[test]
    #[should_panic(expected = "ragged map")]
    fn rejects_ragged_maps() {
        count_squares("##\n###");
    }

    #[test]
    fn rotated_single_square_maps() {
        for m in [
            "#...#\n.....\n.....\n.....\n#...#",
            ".#...\n....#\n.....\n#....\n...#.",
            "..#..\n.....\n#...#\n.....\n..#..",
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
        ] {
            assert_eq!(count_rotated_squares(m), 1, "map:\n{m}");
        }
    }

    #[test]
    fn rotated_six_square_maps() {
        // Four small, one medium, one large.
        for m in [
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
        ] {
            assert_eq!(count_rotated_squares(m), 6, "map:\n{m}");
        }
    }

    #[test]
    fn rotated_dense_map() {
        assert_eq!(
            count_rotated_squares("#.###\n.##.#\n##.##\n.#.#.\n.##.#"),
            5
        );
    }

    #[test]
    fn rotated_full_grid() {
        assert_eq!(count_rotated_squares(&"#######\n".repeat(7)), 196);
    }

    #[test]
    fn rotated_counts_at_least_the_aligned_ones() {
        // Axis-aligned squares are the dr == 0 case, so part 2 is a superset.
        let m = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        assert!(count_rotated_squares(m) >= count_squares(m));
    }

    #[test]
    fn non_square_maps_are_not_over_pruned() {
        // The r2 bound is min(h, r1 + w); check it on both aspect ratios.
        assert_eq!(count_squares("##\n##\n..\n..\n.."), 1, "tall and narrow");
        assert_eq!(count_squares("####\n####"), 3, "wide and short");
        assert_eq!(count_rotated_squares("##\n##\n..\n..\n.."), 1);
        assert_eq!(count_rotated_squares("####\n####"), 3);
    }

    #[test]
    fn trees_are_row_major_sorted() {
        // count_rotated_squares derives `dr >= 0` from this ordering alone, so
        // breaking it would silently drop or double-count squares.
        let g = Grid::parse("#..#\n....\n.#.#\n#...");
        let t = g.trees();
        assert_eq!(t, [(0, 0), (0, 3), (2, 1), (2, 3), (3, 0)]);
        assert!(t.windows(2).all(|w| w[0] < w[1]), "not strictly ascending");
    }

    #[test]
    fn rotated_degenerate_maps_have_no_squares() {
        assert_eq!(count_rotated_squares("....\n....\n....\n...."), 0);
        assert_eq!(count_rotated_squares("####"), 0);
        assert_eq!(count_rotated_squares("#\n#\n#\n#"), 0);
    }
}
