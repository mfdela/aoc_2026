//! Advent of Code 2026 - Day 9
//! https://adventofcode.com/2026/day/9
//!
//! Every tile that is not an obstruction is a trace, and a trace connects in
//! exactly two of the four directions. There are `C(4,2) = 6` ways to pick two
//! of four directions and exactly six trace glyphs, so a glyph *is* a choice of
//! two edges -- nothing is left over in either direction. That reframing is the
//! whole solution: put a variable on every edge between adjacent trace tiles,
//! require exactly two live edges per tile, and the glyphs fall out.
//!
//! Connections are mutual (if a tile connects right, its right neighbour
//! connects left), which is what lets information travel. Two rules suffice,
//! both just restatements of "exactly 2 of 4":
//!
//! ```text
//! live == 2            -> every still-unknown edge is dead
//! live + unknown == 2  -> every still-unknown edge is live
//! ```
//!
//! Applied to a worklist until nothing changes. Each edge changes state at most
//! once, so the whole thing is linear in the number of tiles.
//!
//! What this deliberately does *not* do is reason globally. A region can have
//! many valid completions and still pin individual tiles by a counting argument
//! across the region -- per-tile propagation structurally cannot see that. The
//! puzzle wants the local reading: in the published 10x10 example eight tiles
//! are identical in all sixteen completions of their region, and the expected
//! output still shows them as damaged. See README.md.

/// One of the four edges of a tile.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

use Dir::{Down, Left, Right, Up};

impl Dir {
    const ALL: [Dir; 4] = [Up, Down, Left, Right];

    /// Index into a per-tile `[_; 4]`. Matches `ALL`'s order.
    fn idx(self) -> usize {
        self as usize
    }

    /// The direction a neighbour must connect back along for the link to hold.
    fn opposite(self) -> Dir {
        match self {
            Up => Down,
            Down => Up,
            Left => Right,
            Right => Left,
        }
    }

    /// `(row delta, column delta)` -- row 0 is the top edge.
    fn delta(self) -> (isize, isize) {
        match self {
            Up => (-1, 0),
            Down => (1, 0),
            Left => (0, -1),
            Right => (0, 1),
        }
    }
}

/// A trace tile, i.e. a choice of exactly two directions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shape {
    Vertical,
    Horizontal,
    SouthEast,
    SouthWest,
    NorthEast,
    NorthWest,
}

impl Shape {
    const ALL: [Shape; 6] = [
        Shape::Vertical,
        Shape::Horizontal,
        Shape::SouthEast,
        Shape::SouthWest,
        Shape::NorthEast,
        Shape::NorthWest,
    ];

    /// The two directions this trace connects. The single source of truth for
    /// the shape/direction-pair correspondence; everything else derives from it.
    fn dirs(self) -> [Dir; 2] {
        match self {
            Shape::Vertical => [Up, Down],
            Shape::Horizontal => [Left, Right],
            Shape::SouthEast => [Down, Right],
            Shape::SouthWest => [Down, Left],
            Shape::NorthEast => [Up, Right],
            Shape::NorthWest => [Up, Left],
        }
    }

    fn connects(self, d: Dir) -> bool {
        self.dirs().contains(&d)
    }

    /// Inverse of [`Shape::dirs`]. Panics on a repeated direction, which would
    /// mean a tile connecting twice along one edge.
    fn from_dirs(a: Dir, b: Dir) -> Shape {
        assert!(
            a != b,
            "a trace connects two distinct directions, got {a:?} twice"
        );
        Shape::ALL
            .into_iter()
            .find(|s| s.connects(a) && s.connects(b))
            .expect("all 6 direction pairs are shapes")
    }

    fn from_glyph(b: u8) -> Option<Shape> {
        Some(match b {
            b'|' => Shape::Vertical,
            b'-' => Shape::Horizontal,
            b'F' => Shape::SouthEast,
            b'7' => Shape::SouthWest,
            b'L' => Shape::NorthEast,
            b'J' => Shape::NorthWest,
            _ => return None,
        })
    }

    /// Inverse of [`Shape::from_glyph`]. Only the tests render boards back to
    /// the puzzle's notation; the answer never needs a glyph.
    #[cfg(test)]
    fn glyph(self) -> u8 {
        match self {
            Shape::Vertical => b'|',
            Shape::Horizontal => b'-',
            Shape::SouthEast => b'F',
            Shape::SouthWest => b'7',
            Shape::NorthEast => b'L',
            Shape::NorthWest => b'J',
        }
    }

    /// Repair time for this shape, per the manual.
    fn cost(self) -> u64 {
        match self {
            Shape::Vertical => 2,
            Shape::Horizontal => 3,
            Shape::SouthEast => 5,
            Shape::SouthWest => 7,
            Shape::NorthEast => 11,
            Shape::NorthWest => 13,
        }
    }
}

const OBSTRUCTION: u8 = b'#';
const DAMAGED: u8 = b'.';

/// The parlor floor as read from the input.
struct Board {
    tiles: Vec<u8>,
    width: usize,
    height: usize,
}

impl Board {
    fn parse(input: &str) -> Board {
        let rows = aoc::lines(input);
        let rows: Vec<&str> = rows.into_iter().filter(|r| !r.is_empty()).collect();
        assert!(!rows.is_empty(), "empty board");
        let width = rows[0].len();
        let height = rows.len();
        for (r, row) in rows.iter().enumerate() {
            assert_eq!(
                row.len(),
                width,
                "row {r} is {} tiles wide, expected {width}",
                row.len()
            );
            for (c, b) in row.bytes().enumerate() {
                assert!(
                    b == OBSTRUCTION || b == DAMAGED || Shape::from_glyph(b).is_some(),
                    "row {r} col {c}: {:?} is not a tile",
                    b as char
                );
            }
        }
        let tiles = rows.concat().into_bytes();
        debug_assert_eq!(tiles.len(), width * height);
        Board {
            tiles,
            width,
            height,
        }
    }

    fn idx(&self, r: usize, c: usize) -> usize {
        r * self.width + c
    }

    fn at(&self, r: usize, c: usize) -> u8 {
        self.tiles[self.idx(r, c)]
    }

    fn is_trace(&self, r: usize, c: usize) -> bool {
        self.at(r, c) != OBSTRUCTION
    }

    /// The neighbour one step `d` away, if it is on the board and a trace.
    fn trace_neighbour(&self, r: usize, c: usize, d: Dir) -> Option<(usize, usize)> {
        let (dr, dc) = d.delta();
        let rr = r.checked_add_signed(dr)?;
        let cc = c.checked_add_signed(dc)?;
        if rr >= self.height || cc >= self.width || !self.is_trace(rr, cc) {
            return None;
        }
        Some((rr, cc))
    }

    /// Repair-time multiplier: one, plus one per tile to the top edge, plus a
    /// thousand per tile to the left edge. Columns are the heavy axis.
    fn factor(&self, r: usize, c: usize) -> u64 {
        1 + r as u64 + 1000 * c as u64
    }
}

/// What is known about one edge of one tile.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Edge {
    Unknown,
    Live,
    Dead,
}

/// Edge knowledge for the whole board, propagated to a fixpoint.
struct Traces<'b> {
    board: &'b Board,
    edges: Vec<[Edge; 4]>,
}

impl<'b> Traces<'b> {
    /// Propagate "exactly two connections per trace" until nothing more follows.
    fn solve(board: &'b Board) -> Traces<'b> {
        let mut t = Traces {
            board,
            edges: vec![[Edge::Unknown; 4]; board.tiles.len()],
        };
        let mut work: Vec<usize> = Vec::with_capacity(board.tiles.len());

        // An edge leaving the board or entering an obstruction cannot be a
        // connection. Obstructions themselves get no live edges at all.
        for r in 0..board.height {
            for c in 0..board.width {
                let i = board.idx(r, c);
                if !board.is_trace(r, c) {
                    t.edges[i] = [Edge::Dead; 4];
                    continue;
                }
                for d in Dir::ALL {
                    if board.trace_neighbour(r, c, d).is_none() {
                        t.edges[i][d.idx()] = Edge::Dead;
                    }
                }
                work.push(i);
            }
        }

        // Undamaged tiles state both of their connections outright.
        for r in 0..board.height {
            for c in 0..board.width {
                if let Some(shape) = Shape::from_glyph(board.at(r, c)) {
                    for d in Dir::ALL {
                        let val = if shape.connects(d) {
                            Edge::Live
                        } else {
                            Edge::Dead
                        };
                        t.set(r, c, d, val, &mut work);
                    }
                }
            }
        }

        while let Some(i) = work.pop() {
            let (r, c) = (i / board.width, i % board.width);
            if !board.is_trace(r, c) {
                continue;
            }
            let live = t.count(i, Edge::Live);
            let unknown = t.count(i, Edge::Unknown);
            assert!(
                live <= 2 && live + unknown >= 2,
                "tile ({r},{c}) cannot connect in exactly two directions: \
                 {live} live, {unknown} unknown"
            );
            if unknown == 0 {
                continue;
            }
            // Both rules say the same thing from opposite ends: once only two
            // candidates remain they are forced, and once two are found the
            // rest are excluded.
            let fill = if live == 2 {
                Edge::Dead
            } else if live + unknown == 2 {
                Edge::Live
            } else {
                continue;
            };
            for d in Dir::ALL {
                if t.edges[i][d.idx()] == Edge::Unknown {
                    t.set(r, c, d, fill, &mut work);
                }
            }
        }
        t
    }

    fn count(&self, i: usize, want: Edge) -> usize {
        self.edges[i].iter().filter(|&&e| e == want).count()
    }

    /// Record one edge and mirror it onto the neighbour, queueing both tiles.
    fn set(&mut self, r: usize, c: usize, d: Dir, val: Edge, work: &mut Vec<usize>) {
        debug_assert!(val != Edge::Unknown, "knowledge is never unlearned");
        let i = self.board.idx(r, c);
        match self.edges[i][d.idx()] {
            e if e == val => return,
            Edge::Unknown => {}
            other => panic!("tile ({r},{c}) edge {d:?} is already {other:?}, cannot be {val:?}"),
        }
        self.edges[i][d.idx()] = val;
        work.push(i);
        if let Some((rr, cc)) = self.board.trace_neighbour(r, c, d) {
            let j = self.board.idx(rr, cc);
            let back = d.opposite().idx();
            // A connection is mutual, so the neighbour's facing edge agrees.
            match self.edges[j][back] {
                e if e == val => {}
                Edge::Unknown => {
                    self.edges[j][back] = val;
                    work.push(j);
                }
                other => panic!(
                    "({r},{c}) {d:?} is {val:?} but ({rr},{cc}) {:?} is {other:?}",
                    d.opposite()
                ),
            }
        }
    }

    /// The tile's shape, once both its connections are known.
    fn shape_at(&self, r: usize, c: usize) -> Option<Shape> {
        if !self.board.is_trace(r, c) {
            return None;
        }
        let i = self.board.idx(r, c);
        let mut live = Dir::ALL
            .into_iter()
            .filter(|d| self.edges[i][d.idx()] == Edge::Live);
        let (a, b) = (live.next()?, live.next()?);
        debug_assert!(live.next().is_none(), "a trace connects exactly twice");
        Some(Shape::from_dirs(a, b))
    }

    /// Total repair time over every tile whose shape is known.
    fn repair_time(&self) -> u64 {
        let mut total = 0;
        for r in 0..self.board.height {
            for c in 0..self.board.width {
                if let Some(s) = self.shape_at(r, c) {
                    // Both factors are small; the sum needs 64 bits regardless.
                    total += s.cost() * self.board.factor(r, c);
                }
            }
        }
        total
    }

    /// The board with every deduced shape filled in. Mirrors the puzzle's own
    /// worked examples, so tests can compare tile by tile rather than trusting
    /// a single total to name the tile it got wrong.
    #[cfg(test)]
    fn render(&self) -> String {
        let mut out = String::with_capacity((self.board.width + 1) * self.board.height);
        for r in 0..self.board.height {
            for c in 0..self.board.width {
                out.push(match self.shape_at(r, c) {
                    Some(s) => s.glyph() as char,
                    None if self.board.is_trace(r, c) => DAMAGED as char,
                    None => OBSTRUCTION as char,
                });
            }
            if r + 1 < self.board.height {
                out.push('\n');
            }
        }
        out
    }
}

/// One valid way to fill a single component, as the edge states it implies.
struct Completion {
    cells: Vec<(usize, [Edge; 4])>,
    /// Edges this completion turns on, each listed once. Canonical form: named
    /// from the upper/left endpoint, so the pair is never counted twice.
    links: Vec<(usize, usize)>,
}

/// Union-find with rollback over the trace tiles, tracking each set's size and
/// its summed degree. A set is a finished cycle exactly when every tile in it
/// has both connections, i.e. `sum_degree == 2 * size` -- which is the whole
/// basis of the search's pruning.
struct Loops {
    parent: Vec<usize>,
    size: Vec<u32>,
    degree: Vec<u8>,
    sum_degree: Vec<u32>,
    undo: Vec<Undo>,
}

enum Undo {
    /// `cell` gained a connection, counted into `root`'s total.
    Degree { cell: usize, root: usize },
    /// `child` was absorbed into `parent`.
    Union { child: usize, parent: usize },
}

impl Loops {
    fn new(n: usize) -> Loops {
        Loops {
            parent: (0..n).collect(),
            size: vec![1; n],
            degree: vec![0; n],
            sum_degree: vec![0; n],
            undo: Vec::new(),
        }
    }

    fn find(&self, mut x: usize) -> usize {
        // No path compression: rollback has to be exact, and union by size
        // already keeps the trees shallow.
        while self.parent[x] != x {
            x = self.parent[x];
        }
        x
    }

    fn mark(&self) -> usize {
        self.undo.len()
    }

    fn rollback(&mut self, mark: usize) {
        while self.undo.len() > mark {
            match self.undo.pop().expect("mark is in the past") {
                Undo::Degree { cell, root } => {
                    self.degree[cell] -= 1;
                    self.sum_degree[root] -= 1;
                }
                Undo::Union { child, parent } => {
                    self.parent[child] = child;
                    self.size[parent] -= self.size[child];
                    self.sum_degree[parent] -= self.sum_degree[child];
                }
            }
        }
    }

    /// Record a connection between two adjacent tiles.
    fn link(&mut self, a: usize, b: usize) {
        for cell in [a, b] {
            let root = self.find(cell);
            self.degree[cell] += 1;
            self.sum_degree[root] += 1;
            self.undo.push(Undo::Degree { cell, root });
        }
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            return; // closes a loop; the caller decides whether that is legal
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        self.sum_degree[ra] += self.sum_degree[rb];
        self.undo.push(Undo::Union {
            child: rb,
            parent: ra,
        });
    }

    /// True once this set is a closed cycle of exactly `total` tiles.
    fn is_whole_loop(&self, cell: usize, total: u32) -> bool {
        let r = self.find(cell);
        self.size[r] == total && self.sum_degree[r] == 2 * total
    }

    /// True if this set has closed into a cycle that misses some tiles.
    fn is_short_loop(&self, cell: usize, total: u32) -> bool {
        let r = self.find(cell);
        self.sum_degree[r] == 2 * self.size[r] && self.size[r] < total
    }
}

impl<'b> Traces<'b> {
    fn trace_count(&self) -> u32 {
        self.board
            .tiles
            .iter()
            .filter(|&&b| b != OBSTRUCTION)
            .count() as u32
    }

    /// Tiles joined by still-undecided edges. An undecided edge always has two
    /// undecided endpoints, so every such edge lies inside one component and
    /// the components can be filled independently of each other.
    fn components(&self) -> Vec<Vec<usize>> {
        let mut seen = vec![false; self.edges.len()];
        let mut out = Vec::new();
        for start in 0..self.edges.len() {
            if seen[start] || !self.edges[start].contains(&Edge::Unknown) {
                continue;
            }
            let mut comp = Vec::new();
            let mut stack = vec![start];
            seen[start] = true;
            while let Some(i) = stack.pop() {
                comp.push(i);
                let (r, c) = (i / self.board.width, i % self.board.width);
                for d in Dir::ALL {
                    if self.edges[i][d.idx()] != Edge::Unknown {
                        continue;
                    }
                    let (rr, cc) = self
                        .board
                        .trace_neighbour(r, c, d)
                        .expect("an undecided edge has a trace on both ends");
                    let j = self.board.idx(rr, cc);
                    if !seen[j] {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
            comp.sort_unstable();
            out.push(comp);
        }
        out
    }

    /// Every way to fill one component, by trying both values of each undecided
    /// edge and propagating the same two rules within the component.
    fn component_completions(&self, comp: &[usize]) -> Vec<Completion> {
        let local: std::collections::HashMap<usize, usize> =
            comp.iter().enumerate().map(|(n, &i)| (i, n)).collect();
        let start: Vec<[Edge; 4]> = comp.iter().map(|&i| self.edges[i]).collect();
        let width = self.board.width;

        // Mirror an edge onto its neighbour inside the component, then apply
        // "exactly 2 of 4" until it settles. `false` means contradiction.
        let settle = |state: &mut Vec<[Edge; 4]>, seed: Vec<usize>| -> bool {
            let mut work = seed;
            while let Some(n) = work.pop() {
                let live = state[n].iter().filter(|&&e| e == Edge::Live).count();
                let unknown = state[n].iter().filter(|&&e| e == Edge::Unknown).count();
                if live > 2 || live + unknown < 2 {
                    return false;
                }
                if unknown == 0 {
                    continue;
                }
                let fill = if live == 2 {
                    Edge::Dead
                } else if live + unknown == 2 {
                    Edge::Live
                } else {
                    continue;
                };
                let (r, c) = (comp[n] / width, comp[n] % width);
                for d in Dir::ALL {
                    if state[n][d.idx()] != Edge::Unknown {
                        continue;
                    }
                    state[n][d.idx()] = fill;
                    work.push(n);
                    let (rr, cc) = self
                        .board
                        .trace_neighbour(r, c, d)
                        .expect("undecided implies a trace neighbour");
                    let m = local[&self.board.idx(rr, cc)];
                    let back = d.opposite().idx();
                    match state[m][back] {
                        e if e == fill => {}
                        Edge::Unknown => {
                            state[m][back] = fill;
                            work.push(m);
                        }
                        _ => return false,
                    }
                }
            }
            true
        };

        let mut out = Vec::new();
        let mut stack = vec![start];
        while let Some(state) = stack.pop() {
            let pick = state.iter().position(|e| e.contains(&Edge::Unknown));
            let Some(n) = pick else {
                // Settled: record the tiles and the edges newly switched on.
                let mut links = Vec::new();
                for (n, &i) in comp.iter().enumerate() {
                    let (r, c) = (i / width, i % width);
                    // Down and Right only, so each edge is named once.
                    for d in [Down, Right] {
                        if self.edges[i][d.idx()] == Edge::Unknown
                            && state[n][d.idx()] == Edge::Live
                        {
                            let (rr, cc) = self
                                .board
                                .trace_neighbour(r, c, d)
                                .expect("live implies a trace neighbour");
                            links.push((i, self.board.idx(rr, cc)));
                        }
                    }
                }
                out.push(Completion {
                    cells: comp.iter().copied().zip(state.iter().copied()).collect(),
                    links,
                });
                continue;
            };
            let d = state[n]
                .iter()
                .position(|&e| e == Edge::Unknown)
                .expect("position found an unknown");
            for val in [Edge::Live, Edge::Dead] {
                let mut next = state.clone();
                next[n][d] = val;
                let dir = Dir::ALL[d];
                let (r, c) = (comp[n] / width, comp[n] % width);
                let (rr, cc) = self
                    .board
                    .trace_neighbour(r, c, dir)
                    .expect("undecided implies a trace neighbour");
                let m = local[&self.board.idx(rr, cc)];
                let back = dir.opposite().idx();
                match next[m][back] {
                    e if e == val => {}
                    Edge::Unknown => next[m][back] = val,
                    _ => continue,
                }
                if settle(&mut next, vec![n, m]) {
                    stack.push(next);
                }
            }
        }
        out
    }

    /// Fill every damaged trace so the board is one closed loop.
    ///
    /// The components are independent as far as the "two connections" rule
    /// goes, so each is enumerated once; the only thing that couples them is
    /// connectivity. Hence the single prune that makes this finish: a set of
    /// tiles may close into a cycle only if that cycle is the whole board.
    /// Without it the real board offers about 10^134 combinations.
    fn single_loops(&self, want: usize) -> Vec<Vec<[Edge; 4]>> {
        let total = self.trace_count();
        let mut options: Vec<Vec<Completion>> = self
            .components()
            .iter()
            .map(|c| self.component_completions(c))
            .collect();
        // Fewest choices first: contradictions surface sooner.
        options.sort_by_key(|o| o.len());

        let mut loops = Loops::new(self.edges.len());
        for (i, e) in self.edges.iter().enumerate() {
            let (r, c) = (i / self.board.width, i % self.board.width);
            for d in [Down, Right] {
                if e[d.idx()] == Edge::Live {
                    let (rr, cc) = self
                        .board
                        .trace_neighbour(r, c, d)
                        .expect("live implies a trace neighbour");
                    loops.link(i, self.board.idx(rr, cc));
                }
            }
        }
        let anchor = self
            .board
            .tiles
            .iter()
            .position(|&b| b != OBSTRUCTION)
            .expect("a board has at least one trace");

        let mut found = Vec::new();
        let mut chosen: Vec<&Completion> = Vec::new();
        self.search(
            &options,
            0,
            &mut loops,
            total,
            anchor,
            want,
            &mut chosen,
            &mut found,
        );
        found
    }

    #[allow(clippy::too_many_arguments)]
    fn search<'c>(
        &self,
        options: &'c [Vec<Completion>],
        k: usize,
        loops: &mut Loops,
        total: u32,
        anchor: usize,
        want: usize,
        chosen: &mut Vec<&'c Completion>,
        found: &mut Vec<Vec<[Edge; 4]>>,
    ) {
        if found.len() >= want {
            return;
        }
        if k == options.len() {
            if loops.is_whole_loop(anchor, total) {
                let mut edges = self.edges.clone();
                for completion in chosen.iter() {
                    for &(i, state) in &completion.cells {
                        edges[i] = state;
                    }
                }
                found.push(edges);
            }
            return;
        }
        for completion in &options[k] {
            let mark = loops.mark();
            for &(a, b) in &completion.links {
                loops.link(a, b);
            }
            // Legal only if no set has closed into a loop short of the board.
            let short = completion
                .links
                .iter()
                .any(|&(a, _)| loops.is_short_loop(a, total));
            if !short {
                chosen.push(completion);
                self.search(options, k + 1, loops, total, anchor, want, chosen, found);
                chosen.pop();
            }
            loops.rollback(mark);
            if found.len() >= want {
                return;
            }
        }
    }

    /// The board filled into a single loop. Panics if there is none.
    fn single_loop(&self) -> Traces<'b> {
        let mut found = self.single_loops(1);
        assert!(
            !found.is_empty(),
            "no way to fill the damaged traces as one closed loop"
        );
        Traces {
            board: self.board,
            edges: found.pop().expect("checked non-empty"),
        }
    }
}

fn part1(input: &str) -> impl std::fmt::Display {
    let board = Board::parse(input);
    Traces::solve(&board).repair_time()
}

fn part2(input: &str) -> impl std::fmt::Display {
    let board = Board::parse(input);
    Traces::solve(&board).single_loop().repair_time()
}

fn main() {
    let input = aoc::input!();
    let t = std::time::Instant::now();
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
    eprintln!("({:.2?})", t.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 6x6 worked example, and its expected deductions.
    const EXAMPLE: &str = "\
...#..
......
F...F.
L..7..
......
...#..";
    const EXAMPLE_DONE: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

    /// The tiny loop, stated in the puzzle as 50104.
    const TINY: &str = "\
F-7
|#|
L-J";

    /// The 10x10 example. Its expected output still shows damaged tiles that a
    /// global argument would pin, which is what fixes the local reading.
    const BIG: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
    const BIG_DONE: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

    // ---- the six shapes are exactly the six direction pairs ----

    #[test]
    fn every_direction_pair_is_exactly_one_shape() {
        let mut seen = Vec::new();
        for a in Dir::ALL {
            for b in Dir::ALL {
                if a == b {
                    continue;
                }
                let s = Shape::from_dirs(a, b);
                assert!(
                    s.connects(a) && s.connects(b),
                    "{s:?} must join {a:?},{b:?}"
                );
                // Unordered: both orders name the same shape.
                assert_eq!(s, Shape::from_dirs(b, a));
                if !seen.contains(&s) {
                    seen.push(s);
                }
            }
        }
        assert_eq!(
            seen.len(),
            6,
            "4 choose 2 = 6 pairs must cover all 6 shapes"
        );
    }

    #[test]
    fn shapes_round_trip_through_dirs_and_glyphs() {
        for s in Shape::ALL {
            let [a, b] = s.dirs();
            assert_eq!(Shape::from_dirs(a, b), s);
            assert_eq!(Shape::from_glyph(s.glyph()), Some(s));
            assert_eq!(s.dirs().len(), 2);
        }
    }

    #[test]
    fn opposite_is_an_involution_and_never_fixed() {
        for d in Dir::ALL {
            assert_eq!(d.opposite().opposite(), d);
            assert_ne!(d.opposite(), d);
            let (dr, dc) = d.delta();
            let (br, bc) = d.opposite().delta();
            assert_eq!((dr + br, dc + bc), (0, 0), "opposite deltas cancel");
        }
    }

    #[test]
    fn non_glyphs_are_not_shapes() {
        for b in [b'.', b'#', b'x', b' ', b'+'] {
            assert_eq!(Shape::from_glyph(b), None, "{:?}", b as char);
        }
    }

    #[test]
    #[should_panic(expected = "two distinct directions")]
    fn a_trace_cannot_connect_twice_along_one_edge() {
        Shape::from_dirs(Up, Up);
    }

    // ---- the published examples, tile by tile ----

    #[test]
    fn deduces_the_six_by_six_example() {
        let board = Board::parse(EXAMPLE);
        let t = Traces::solve(&board);
        assert_eq!(t.render(), EXAMPLE_DONE);
        assert_eq!(t.repair_time(), 290521);
    }

    #[test]
    fn the_tiny_loop_is_already_complete() {
        let board = Board::parse(TINY);
        let t = Traces::solve(&board);
        // Nothing to deduce: it comes in finished and must stay that way.
        assert_eq!(t.render(), TINY);
        assert_eq!(t.repair_time(), 50104);
    }

    #[test]
    fn deduces_the_ten_by_ten_example() {
        let board = Board::parse(BIG);
        let t = Traces::solve(&board);
        assert_eq!(t.render(), BIG_DONE);
        assert_eq!(t.repair_time(), 1853455);
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE).to_string(), "290521");
        assert_eq!(part1(TINY).to_string(), "50104");
        assert_eq!(part1(BIG).to_string(), "1853455");
    }

    /// The puzzle's own arithmetic for the tiny loop, tile by tile, so a wrong
    /// weighting cannot hide inside a matching total.
    #[test]
    fn repair_time_weights_columns_by_a_thousand() {
        let board = Board::parse(TINY);
        assert_eq!(board.factor(0, 0), 1);
        assert_eq!(board.factor(1, 0), 2);
        assert_eq!(board.factor(0, 1), 1001);
        assert_eq!(board.factor(2, 2), 2003);
        let t = Traces::solve(&board);
        let terms: Vec<u64> = (0..3)
            .flat_map(|r| (0..3).map(move |c| (r, c)))
            .filter_map(|(r, c)| t.shape_at(r, c).map(|s| s.cost() * board.factor(r, c)))
            .collect();
        assert_eq!(terms, vec![5, 3003, 14007, 4, 4004, 33, 3009, 26039]);
        assert_eq!(terms.iter().sum::<u64>(), 50104);
    }

    #[test]
    fn a_full_width_board_still_weights_the_last_column() {
        // The manual's own claim: the far corner of a 26-tall, 3-wide board.
        let board = Board::parse(&vec!["...".to_string(); 26].join("\n"));
        assert_eq!(board.factor(25, 2), 2026);
    }

    // ---- structural invariants ----

    #[test]
    fn links_are_mutual_and_tiles_connect_at_most_twice() {
        for src in [EXAMPLE, TINY, BIG, real_input().as_str()] {
            let board = Board::parse(src);
            let t = Traces::solve(&board);
            for r in 0..board.height {
                for c in 0..board.width {
                    let i = board.idx(r, c);
                    let live = t.count(i, Edge::Live);
                    let unknown = t.count(i, Edge::Unknown);
                    if !board.is_trace(r, c) {
                        assert_eq!(live, 0, "obstruction ({r},{c}) connects to nothing");
                        continue;
                    }
                    assert!(live <= 2, "tile ({r},{c}) connects {live} times");
                    assert!(live + unknown >= 2, "tile ({r},{c}) can never reach two");
                    assert_eq!(
                        t.shape_at(r, c).is_some(),
                        live == 2,
                        "tile ({r},{c}) is deduced exactly when both links are known"
                    );
                    for d in Dir::ALL {
                        match board.trace_neighbour(r, c, d) {
                            // Mutuality: the only thing that carries information.
                            Some((rr, cc)) => assert_eq!(
                                t.edges[i][d.idx()],
                                t.edges[board.idx(rr, cc)][d.opposite().idx()],
                                "({r},{c}) {d:?} disagrees with ({rr},{cc})"
                            ),
                            None => assert_eq!(
                                t.edges[i][d.idx()],
                                Edge::Dead,
                                "({r},{c}) {d:?} leaves the board or enters an obstruction"
                            ),
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn known_tiles_are_never_contradicted() {
        for src in [EXAMPLE, TINY, BIG, real_input().as_str()] {
            let board = Board::parse(src);
            let t = Traces::solve(&board);
            for r in 0..board.height {
                for c in 0..board.width {
                    if let Some(given) = Shape::from_glyph(board.at(r, c)) {
                        assert_eq!(
                            t.shape_at(r, c),
                            Some(given),
                            "tile ({r},{c}) was rewritten"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn deduction_only_ever_adds_tiles() {
        for src in [EXAMPLE, TINY, BIG, real_input().as_str()] {
            let board = Board::parse(src);
            let out = Traces::solve(&board).render();
            for (a, b) in board.tiles.iter().zip(out.bytes().filter(|&b| b != b'\n')) {
                match *a {
                    DAMAGED => assert!(b == DAMAGED || Shape::from_glyph(b).is_some()),
                    OBSTRUCTION => {
                        assert_eq!(b, OBSTRUCTION, "an obstruction became {:?}", b as char)
                    }
                    given => assert_eq!(b, given, "a known tile changed"),
                }
            }
        }
    }

    // ---- parse rejections ----

    #[test]
    #[should_panic(expected = "row 1 is 2 tiles wide, expected 3")]
    fn ragged_boards_are_rejected() {
        Board::parse("...\n..\n...");
    }

    #[test]
    #[should_panic(expected = "empty board")]
    fn empty_boards_are_rejected() {
        Board::parse("\n\n");
    }

    #[test]
    #[should_panic(expected = "is not a tile")]
    fn unknown_tiles_are_rejected() {
        Board::parse("...\n.x.\n...");
    }

    #[test]
    #[should_panic(expected = "cannot connect in exactly two directions")]
    fn a_tile_walled_in_on_three_sides_is_unsatisfiable() {
        // Only one edge is available, but a trace needs two.
        let board = Board::parse("###\n#.#\n#.#");
        Traces::solve(&board);
    }

    #[test]
    #[should_panic(expected = "cannot be")]
    fn a_given_tile_pointing_into_a_wall_is_rejected() {
        // The `L` demands an upward link, but the board edge forbids it.
        let board = Board::parse("L-7\n|.|\nL-J");
        Traces::solve(&board);
    }

    // ---- an independent reference: brute force over glyphs ----

    /// Every valid completion of a board, found by trying all six glyphs per
    /// damaged tile in reading order. Shares no code with the propagator: it
    /// never reasons about edge variables, only about whether a placed glyph
    /// agrees with its already-placed up/left neighbours and the board rim.
    fn all_completions(board: &Board, cap: usize) -> Vec<String> {
        fn fits(board: &Board, placed: &[u8], r: usize, c: usize, s: Shape) -> bool {
            for d in Dir::ALL {
                let wants = s.connects(d);
                match board.trace_neighbour(r, c, d) {
                    None => {
                        if wants {
                            return false;
                        }
                    }
                    Some((rr, cc)) => {
                        // Only already-placed neighbours can be checked now;
                        // later tiles check back against this one.
                        let j = board.idx(rr, cc);
                        if (rr, cc) < (r, c) {
                            let theirs = Shape::from_glyph(placed[j]).expect("placed");
                            if theirs.connects(d.opposite()) != wants {
                                return false;
                            }
                        }
                    }
                }
            }
            true
        }
        fn go(board: &Board, placed: &mut Vec<u8>, i: usize, out: &mut Vec<String>, cap: usize) {
            if out.len() >= cap {
                return;
            }
            if i == placed.len() {
                let mut s = String::new();
                for r in 0..board.height {
                    if r > 0 {
                        s.push('\n');
                    }
                    for c in 0..board.width {
                        s.push(placed[board.idx(r, c)] as char);
                    }
                }
                out.push(s);
                return;
            }
            let (r, c) = (i / board.width, i % board.width);
            if !board.is_trace(r, c) {
                go(board, placed, i + 1, out, cap);
                return;
            }
            let given = Shape::from_glyph(board.tiles[i]);
            for s in Shape::ALL {
                if given.is_some_and(|g| g != s) || !fits(board, placed, r, c, s) {
                    continue;
                }
                placed[i] = s.glyph();
                go(board, placed, i + 1, out, cap);
                placed[i] = DAMAGED;
            }
        }
        let mut placed = board.tiles.clone();
        for b in placed.iter_mut() {
            if *b != OBSTRUCTION {
                *b = DAMAGED;
            }
        }
        let mut out = Vec::new();
        go(board, &mut placed, 0, &mut out, cap);
        out
    }

    #[test]
    fn brute_force_finds_the_tiny_loops_only_completion() {
        let board = Board::parse(TINY);
        assert_eq!(all_completions(&board, 99), vec![TINY.to_string()]);
    }

    /// The propagator may deduce *less* than is knowable, but never anything
    /// false: every tile it commits to must read the same in all completions.
    #[test]
    fn propagation_never_contradicts_a_completion() {
        for src in [TINY, EXAMPLE, BIG] {
            let board = Board::parse(src);
            let deduced = Traces::solve(&board).render();
            let all = all_completions(&board, 20_000);
            assert!(!all.is_empty(), "board must be completable");
            for full in &all {
                for (got, want) in deduced.bytes().zip(full.bytes()) {
                    if got != DAMAGED {
                        assert_eq!(
                            got, want,
                            "deduced {:?}, completion says {:?}",
                            got as char, want as char
                        );
                    }
                }
            }
        }
    }

    /// And the tiles it leaves damaged really are undecidable *locally*, which
    /// is the reading the puzzle wants. In the 10x10 example eight of them are
    /// nonetheless identical across all sixteen completions of their region --
    /// provably knowable, yet the expected output still shows them damaged.
    #[test]
    fn leftover_tiles_are_locally_undecidable_though_some_are_globally_forced() {
        let board = Board::parse(BIG);
        let deduced = Traces::solve(&board).render();
        let all = all_completions(&board, 20_000);
        let mut ambiguous = 0;
        let mut globally_forced = 0;
        for (i, got) in deduced.bytes().filter(|&b| b != b'\n').enumerate() {
            if got != DAMAGED {
                continue;
            }
            let variants: Vec<u8> = all
                .iter()
                .map(|f| {
                    f.bytes()
                        .filter(|&b| b != b'\n')
                        .nth(i)
                        .expect("same shape")
                })
                .collect();
            if variants.iter().all(|&v| v == variants[0]) {
                globally_forced += 1;
            } else {
                ambiguous += 1;
            }
        }
        assert_eq!(
            globally_forced, 8,
            "the 10x10 example's pinned-but-undeduced tiles"
        );
        assert_eq!(ambiguous, 24);
        // Decisive: the puzzle's own expected output leaves those 8 damaged, so
        // "as many as you can deduce" means local propagation, not all-models.
        assert_eq!(deduced, BIG_DONE);
    }

    // ---- part two: one single closed loop ----

    const P2_EXAMPLE_DONE: &str = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ";
    const P2_BIG_DONE: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J";

    /// Walk the loop one step at a time from the rendered glyphs, sharing no
    /// code with the search: follow whichever of the tile's two connections is
    /// not the one just arrived along, and count tiles until back at the start.
    /// Returns (tiles visited, trace tiles on the board).
    fn walk_loop(board: &Board, filled: &str) -> (usize, usize) {
        let glyphs: Vec<u8> = filled.bytes().filter(|&b| b != b'\n').collect();
        assert_eq!(glyphs.len(), board.tiles.len());
        let shape_at = |r: usize, c: usize| Shape::from_glyph(glyphs[board.idx(r, c)]);
        let traces = (0..board.height)
            .flat_map(|r| (0..board.width).map(move |c| (r, c)))
            .filter(|&(r, c)| board.is_trace(r, c))
            .count();
        let start = (0..board.height)
            .flat_map(|r| (0..board.width).map(move |c| (r, c)))
            .find(|&(r, c)| board.is_trace(r, c))
            .expect("a board has a trace");
        // Mutuality must hold everywhere, else "follow the other end" is a lie.
        for r in 0..board.height {
            for c in 0..board.width {
                if let Some(s) = shape_at(r, c) {
                    for d in s.dirs() {
                        let (rr, cc) = board
                            .trace_neighbour(r, c, d)
                            .expect("a filled trace never points off-board");
                        assert!(
                            shape_at(rr, cc).expect("filled").connects(d.opposite()),
                            "({r},{c}) {d:?} is not matched by ({rr},{cc})"
                        );
                    }
                } else {
                    assert!(!board.is_trace(r, c), "tile ({r},{c}) was left damaged");
                }
            }
        }
        let mut prev: Option<(usize, usize)> = None;
        let mut cur = start;
        let mut visited = 0;
        loop {
            let [a, b] = shape_at(cur.0, cur.1).expect("filled").dirs();
            let step = |d: Dir| {
                board
                    .trace_neighbour(cur.0, cur.1, d)
                    .expect("filled traces stay on the board")
            };
            let (na, nb) = (step(a), step(b));
            let next = if Some(na) == prev { nb } else { na };
            prev = Some(cur);
            cur = next;
            visited += 1;
            if cur == start {
                break;
            }
            assert!(visited <= traces, "walk did not terminate");
        }
        (visited, traces)
    }

    #[test]
    fn completes_the_six_by_six_example_into_one_loop() {
        let board = Board::parse(EXAMPLE);
        let filled = Traces::solve(&board).single_loop();
        assert_eq!(filled.render(), P2_EXAMPLE_DONE);
        assert_eq!(filled.repair_time(), 662985);
    }

    #[test]
    fn completes_the_ten_by_ten_example_into_one_loop() {
        let board = Board::parse(BIG);
        let filled = Traces::solve(&board).single_loop();
        assert_eq!(filled.render(), P2_BIG_DONE);
        assert_eq!(filled.repair_time(), 2663193);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE).to_string(), "662985");
        assert_eq!(part2(BIG).to_string(), "2663193");
        // Already one closed loop, so completing it changes nothing.
        assert_eq!(part2(TINY).to_string(), "50104");
    }

    #[test]
    fn the_completed_board_is_one_loop_over_every_trace() {
        for src in [TINY, EXAMPLE, BIG, real_input().as_str()] {
            let board = Board::parse(src);
            let filled = Traces::solve(&board).single_loop();
            let (visited, traces) = walk_loop(&board, &filled.render());
            assert_eq!(visited, traces, "one loop must cover every trace tile");
        }
    }

    /// The single-loop requirement pins the board: there is exactly one way to
    /// fill it. That is what makes part 2 trustworthy -- no tie-break to pick
    /// wrong, and it also settles part 1's locally-undecidable tiles.
    #[test]
    fn the_single_loop_completion_is_unique() {
        for src in [TINY, EXAMPLE, BIG, real_input().as_str()] {
            let board = Board::parse(src);
            let found = Traces::solve(&board).single_loops(3);
            assert_eq!(found.len(), 1, "expected exactly one single-loop filling");
        }
    }

    #[test]
    fn completion_only_fills_damage_and_keeps_every_given_tile() {
        for src in [EXAMPLE, BIG, real_input().as_str()] {
            let board = Board::parse(src);
            let filled = Traces::solve(&board).single_loop();
            let out = filled.render();
            assert!(
                !out.contains(DAMAGED as char),
                "damage must be fully repaired"
            );
            for (a, b) in board.tiles.iter().zip(out.bytes().filter(|&b| b != b'\n')) {
                match *a {
                    DAMAGED => assert!(Shape::from_glyph(b).is_some()),
                    OBSTRUCTION => assert_eq!(b, OBSTRUCTION),
                    given => assert_eq!(b, given, "a given tile was rewritten"),
                }
            }
        }
    }

    /// Part 2 scores every tile, part 1 only the deduced ones, so part 2 is
    /// strictly larger on any board that had undeduced damage left.
    #[test]
    fn completing_the_loop_can_only_add_repair_time() {
        for src in [EXAMPLE, BIG, real_input().as_str()] {
            let board = Board::parse(src);
            let partial = Traces::solve(&board);
            let filled = partial.single_loop();
            assert!(
                filled.repair_time() > partial.repair_time(),
                "filling the remaining damage must add time"
            );
        }
    }

    #[test]
    #[should_panic(expected = "no way to fill the damaged traces as one closed loop")]
    fn two_separated_regions_can_never_be_one_loop() {
        // Each 2x2 block is forced into its own little loop, so the board is
        // two loops and no completion can join them across the wall.
        let board = Board::parse("..#..\n..#..");
        Traces::solve(&board).single_loop();
    }

    #[test]
    fn a_component_enumerates_all_of_its_fillings() {
        let board = Board::parse(BIG);
        let t = Traces::solve(&board);
        let comps = t.components();
        assert_eq!(comps.len(), 2, "the 10x10 example leaves two free regions");
        let counts: Vec<usize> = comps
            .iter()
            .map(|c| t.component_completions(c).len())
            .collect();
        // Matches the exhaustive brute force over glyphs: 16 and 6 fillings.
        assert_eq!(
            counts
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<_>>(),
            [6, 16].into_iter().collect()
        );
        // Every filling must leave the component fully decided.
        for c in &comps {
            for completion in t.component_completions(c) {
                for (_, state) in &completion.cells {
                    assert_eq!(state.iter().filter(|&&e| e == Edge::Live).count(), 2);
                    assert!(!state.contains(&Edge::Unknown));
                }
            }
        }
    }

    // ---- the real board ----

    fn real_input() -> String {
        aoc::input!()
    }

    #[test]
    fn real_board_is_a_square_grid_of_the_expected_census() {
        let board = Board::parse(&real_input());
        assert_eq!((board.height, board.width), (140, 140));
        let obstructions = board.tiles.iter().filter(|&&b| b == OBSTRUCTION).count();
        let damaged = board.tiles.iter().filter(|&&b| b == DAMAGED).count();
        assert_eq!(obstructions, 574);
        assert_eq!(damaged, 13244);
        assert_eq!(obstructions + damaged + 5782, 140 * 140);
    }

    #[test]
    fn real_board_deduces_most_but_not_all_of_the_damage() {
        let board = Board::parse(&real_input());
        let t = Traces::solve(&board);
        let left = t.render().bytes().filter(|&b| b == DAMAGED).count();
        assert_eq!(left, 2027, "tiles still undecidable by local propagation");
        assert_eq!(13244 - left, 11217, "damaged tiles deduced");
        assert_eq!(t.components().len(), 228, "independent free regions");
    }

    /// Both totals need 64 bits, and each is cross-checked against a recount
    /// taken from the rendered board rather than from the summing loop itself.
    /// The answers themselves stay out of the repo.
    #[test]
    fn real_board_totals_need_64_bits_and_survive_a_recount() {
        let input = real_input();
        let board = Board::parse(&input);
        let recount = |t: &Traces| -> u64 {
            t.render()
                .lines()
                .enumerate()
                .flat_map(|(r, row)| row.chars().enumerate().map(move |(c, ch)| (r, c, ch)))
                .filter_map(|(r, c, ch)| {
                    Shape::from_glyph(ch as u8).map(|s| s.cost() * board.factor(r, c))
                })
                .sum()
        };
        let partial = Traces::solve(&board);
        let filled = partial.single_loop();
        for t in [&partial, &filled] {
            assert!(t.repair_time() > i32::MAX as u64, "needs 64 bits");
            assert_eq!(
                t.repair_time(),
                recount(t),
                "total disagrees with a recount"
            );
        }
        assert_eq!(part1(&input).to_string(), partial.repair_time().to_string());
        assert_eq!(part2(&input).to_string(), filled.repair_time().to_string());
    }
}
