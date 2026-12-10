//! Advent of Code 2026 - Day 10: Icy Expanse
//! https://adventofcode.com/2026/day/10
//!
//! Each region is a maze holding robots and shelters, and we want the fewest
//! single-robot moves that puts every robot on its own shelter. Two things
//! make that a shortest-path problem rather than a puzzle about ordering:
//!
//! 1. Moves are issued one robot at a time and the order is ours to choose, so
//!    a robot's own travel cost is just its maze distance to its shelter.
//! 2. Which robot takes which shelter is a min-cost assignment over those
//!    distances -- not "everyone takes their nearest", which can double-book a
//!    shelter and is genuinely wrong on a board that offers choices.
//!
//! The one thing that could break (1) is two robots needing the same corridor,
//! where stepping aside costs extra moves and the assignment total becomes a
//! lower bound rather than the answer. That cannot happen while no connected
//! region of open tiles holds two robots, which `fewest_instructions` asserts
//! rather than assumes.

const WALL: u8 = b'#';
const ROBOT: u8 = b'@';
const SHELTER: u8 = b'S';

/// One region: a rectangular block of tiles between blank lines.
struct Region<'a> {
    rows: Vec<&'a [u8]>,
    height: usize,
    width: usize,
}

impl<'a> Region<'a> {
    fn parse_all(input: &'a str) -> Vec<Region<'a>> {
        let regions: Vec<Region> = input
            .trim_matches('\n')
            .split("\n\n")
            .map(|block| {
                let rows: Vec<&[u8]> = block
                    .lines()
                    .map(|l| l.trim_end_matches('\r').as_bytes())
                    .filter(|l| !l.is_empty())
                    .collect();
                assert!(!rows.is_empty(), "a region cannot be empty");
                let width = rows[0].len();
                assert!(
                    rows.iter().all(|r| r.len() == width),
                    "region rows are ragged; indexing assumes a rectangle"
                );
                let height = rows.len();
                Region {
                    rows,
                    height,
                    width,
                }
            })
            .collect();
        assert!(!regions.is_empty(), "no regions in the input");
        regions
    }

    fn idx(&self, r: usize, c: usize) -> usize {
        r * self.width + c
    }

    /// Tiles a robot may stand on: anything that is not a crystal.
    fn is_open(&self, r: usize, c: usize) -> bool {
        self.rows[r][c] != WALL
    }

    fn find(&self, kind: u8) -> Vec<(usize, usize)> {
        (0..self.height)
            .flat_map(|r| (0..self.width).map(move |c| (r, c)))
            .filter(|&(r, c)| self.rows[r][c] == kind)
            .collect()
    }

    fn neighbours(&self, r: usize, c: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
        [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)]
            .into_iter()
            .filter_map(move |(dr, dc)| {
                let (rr, cc) = (r as i64 + dr, c as i64 + dc);
                let inside =
                    rr >= 0 && cc >= 0 && (rr as usize) < self.height && (cc as usize) < self.width;
                let (rr, cc) = (rr as usize, cc as usize);
                (inside && self.is_open(rr, cc)).then_some((rr, cc))
            })
    }

    /// Moves needed to reach every open tile from `src`.
    ///
    /// Other robots' starting tiles count as open: we move one robot at a time,
    /// so anyone in the way can be sent on ahead.
    fn steps_from(&self, src: (usize, usize)) -> Vec<Option<u64>> {
        let mut dist = vec![None; self.height * self.width];
        dist[self.idx(src.0, src.1)] = Some(0);
        let mut queue = std::collections::VecDeque::from([src]);
        while let Some((r, c)) = queue.pop_front() {
            let next = dist[self.idx(r, c)].expect("queued tiles are visited") + 1;
            for (rr, cc) in self.neighbours(r, c) {
                if dist[self.idx(rr, cc)].is_none() {
                    dist[self.idx(rr, cc)] = Some(next);
                    queue.push_back((rr, cc));
                }
            }
        }
        dist
    }

    /// Label each open tile with the index of its connected region.
    fn components(&self) -> Vec<Option<usize>> {
        let mut label = vec![None; self.height * self.width];
        let mut next = 0;
        for r in 0..self.height {
            for c in 0..self.width {
                if !self.is_open(r, c) || label[self.idx(r, c)].is_some() {
                    continue;
                }
                let mut stack = vec![(r, c)];
                label[self.idx(r, c)] = Some(next);
                while let Some((y, x)) = stack.pop() {
                    for (yy, xx) in self.neighbours(y, x) {
                        if label[self.idx(yy, xx)].is_none() {
                            label[self.idx(yy, xx)] = Some(next);
                            stack.push((yy, xx));
                        }
                    }
                }
                next += 1;
            }
        }
        label
    }

    /// Distance from every robot to every shelter; `None` where unreachable.
    fn costs(&self) -> Vec<Vec<Option<u64>>> {
        let shelters = self.find(SHELTER);
        self.find(ROBOT)
            .into_iter()
            .map(|robot| {
                let dist = self.steps_from(robot);
                shelters
                    .iter()
                    .map(|&(r, c)| dist[self.idx(r, c)])
                    .collect()
            })
            .collect()
    }

    /// Fewest instructions to shelter every robot in this region.
    fn fewest_instructions(&self) -> u64 {
        let robots = self.find(ROBOT);
        let shelters = self.find(SHELTER);
        assert_eq!(
            robots.len(),
            shelters.len(),
            "region has {} robots but {} shelters, so some robot cannot be sheltered",
            robots.len(),
            shelters.len()
        );

        // Each robot's cost is its own distance only while no two robots share
        // a corridor. Two in one region would have to take turns, which costs
        // extra moves this model does not price, so refuse rather than return
        // a number that is merely a lower bound.
        let label = self.components();
        let mut robots_per_component = std::collections::HashMap::new();
        for &(r, c) in &robots {
            let home = label[self.idx(r, c)].expect("a robot stands on an open tile");
            *robots_per_component.entry(home).or_insert(0usize) += 1;
        }
        assert!(
            robots_per_component.values().all(|&n| n <= 1),
            "two robots share one connected region; they may have to give way, \
             so independent shortest paths would only be a lower bound"
        );

        min_total(&self.costs()).expect("every robot must be able to reach some shelter")
    }
}

/// Cheapest way to give each robot its own shelter.
///
/// Exact, by dynamic programming over the set of shelters already taken:
/// `best[mask]` is the cheapest way to shelter the first `mask.count_ones()`
/// robots using exactly the shelters in `mask`. That is `O(n * 2^m)`, which for
/// a dozen robots is a few thousand steps -- and unlike taking each robot's
/// nearest shelter, it cannot double-book one.
fn min_total(costs: &[Vec<Option<u64>>]) -> Option<u64> {
    let robots = costs.len();
    let shelters = costs.first().map_or(0, |row| row.len());
    assert!(
        costs.iter().all(|row| row.len() == shelters),
        "cost matrix is ragged"
    );
    assert!(
        shelters >= robots,
        "cannot shelter {robots} robots in {shelters} shelters"
    );
    assert!(
        shelters < usize::BITS as usize,
        "{shelters} shelters overflows the bitmask"
    );

    let mut best: Vec<Option<u64>> = vec![None; 1usize << shelters];
    best[0] = Some(0);
    for mask in 0..(1usize << shelters) {
        let Some(so_far) = best[mask] else { continue };
        let robot = (mask as u32).count_ones() as usize;
        if robot == robots {
            continue; // everyone is placed; taking more shelters cannot help
        }
        for shelter in 0..shelters {
            if (mask >> shelter) & 1 == 1 {
                continue;
            }
            let Some(step) = costs[robot][shelter] else {
                continue;
            };
            let taken = mask | (1 << shelter);
            if best[taken].is_none_or(|current| so_far + step < current) {
                best[taken] = Some(so_far + step);
            }
        }
    }
    // Any set of exactly `robots` shelters is a complete placement.
    (0..(1usize << shelters))
        .filter(|m| (*m as u32).count_ones() as usize == robots)
        .filter_map(|m| best[m])
        .min()
}

fn part1(input: &str) -> impl std::fmt::Display {
    Region::parse_all(input)
        .iter()
        .map(|region| region.fewest_instructions())
        .product::<u64>()
}

// ---------------------------------------------------------------------------
// Part 2: broadcast mode.
//
// One instruction now moves every robot in the region at once, and a robot
// that cannot move simply stays. So we are no longer routing robots
// individually -- we are looking for the shortest *word* over {U,D,L,R} that
// happens to deliver all of them at the same moment.
//
// A robot can never leave its own corridor, so each one is a tiny deterministic
// automaton: states are the corridor's cells, a letter moves to the neighbour
// or self-loops at a wall, and the accepting state is the shelter. The answer
// is the shortest word accepted by every automaton at once -- the shortest path
// in their product.
//
// That product is far too big to enumerate: region 1 of the real input holds
// twelve 17-cell mazes, which is 17^12 ~ 6e14 joint states. Two facts rescue
// it. The solutions are shallow (a couple of dozen instructions), and any word
// that solves every maze must also solve any *subset* of them -- so the exact
// optimum of a subset is an admissible lower bound on the whole. Precomputing
// those subset optima (a pattern database, one exact reverse BFS per pair of
// mazes) gives A* a heuristic strong enough to walk almost straight to the
// answer: region 1 settles in a few thousand expansions instead of 6e14.
// ---------------------------------------------------------------------------

/// Up, Down, Left, Right -- the instruction alphabet, in a fixed order.
const MOVES: [(i64, i64); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
const MOVE_NAMES: [u8; 4] = [b'U', b'D', b'L', b'R'];

/// Largest pattern database we are willing to build, in joint states.
const PDB_LIMIT: usize = 2_000_000;

const UNREACHABLE: u32 = u32::MAX;

/// One robot's corridor as an automaton over the instruction alphabet.
struct Maze {
    /// `step[letter][cell]` -- where that instruction leads, or back to `cell`
    /// when a crystal blocks it.
    step: [Vec<u16>; 4],
    start: u16,
    goal: u16,
}

impl Maze {
    fn size(&self) -> usize {
        self.step[0].len()
    }
}

/// Exact distance-to-goal for every joint state of a chosen set of mazes.
///
/// Because a word that shelters all the robots also shelters any subset of
/// them, this table is an admissible (and consistent) heuristic for the full
/// product -- which is what makes the A* below exact.
struct Pattern {
    members: Vec<usize>,
    strides: Vec<usize>,
    dist: Vec<u32>,
}

impl Pattern {
    fn build(mazes: &[Maze], members: Vec<usize>) -> Option<Pattern> {
        let sizes: Vec<usize> = members.iter().map(|&m| mazes[m].size()).collect();
        let total = sizes
            .iter()
            .try_fold(1usize, |acc, &s| acc.checked_mul(s))
            .filter(|&t| t <= PDB_LIMIT)?;

        let mut strides = vec![1usize; members.len()];
        for i in 1..members.len() {
            strides[i] = strides[i - 1] * sizes[i - 1];
        }

        let successor = |state: usize, letter: usize| -> usize {
            members
                .iter()
                .enumerate()
                .map(|(i, &m)| {
                    let cell = (state / strides[i]) % sizes[i];
                    mazes[m].step[letter][cell] as usize * strides[i]
                })
                .sum()
        };

        // Reverse the product automaton into CSR form, then BFS out from the
        // goal so every state learns its true distance to it.
        let mut starts = vec![0u32; total + 1];
        for state in 0..total {
            for letter in 0..4 {
                starts[successor(state, letter) + 1] += 1;
            }
        }
        for i in 0..total {
            starts[i + 1] += starts[i];
        }
        let mut cursor = starts.clone();
        let mut sources = vec![0u32; total * 4];
        for state in 0..total {
            for letter in 0..4 {
                let target = successor(state, letter);
                sources[cursor[target] as usize] = state as u32;
                cursor[target] += 1;
            }
        }

        let goal: usize = members
            .iter()
            .enumerate()
            .map(|(i, &m)| mazes[m].goal as usize * strides[i])
            .sum();
        let mut dist = vec![UNREACHABLE; total];
        dist[goal] = 0;
        let mut queue = std::collections::VecDeque::from([goal]);
        while let Some(state) = queue.pop_front() {
            let next = dist[state] + 1;
            for i in starts[state]..starts[state + 1] {
                let source = sources[i as usize] as usize;
                if dist[source] == UNREACHABLE {
                    dist[source] = next;
                    queue.push_back(source);
                }
            }
        }

        Some(Pattern {
            members,
            strides,
            dist,
        })
    }

    fn lookup(&self, cells: &[u16]) -> u32 {
        let index: usize = self
            .members
            .iter()
            .zip(&self.strides)
            .map(|(&m, &stride)| cells[m] as usize * stride)
            .sum();
        self.dist[index]
    }
}

/// Shortest-word search over the product of a region's mazes.
struct Broadcast<'a> {
    mazes: &'a [Maze],
    offsets: Vec<u32>,
    masks: Vec<u64>,
    patterns: Vec<Pattern>,
}

impl<'a> Broadcast<'a> {
    fn new(mazes: &'a [Maze]) -> Broadcast<'a> {
        // Pack one joint state into a u64, a few bits per maze.
        let mut offsets = Vec::with_capacity(mazes.len());
        let mut masks = Vec::with_capacity(mazes.len());
        let mut at = 0u32;
        for maze in mazes {
            let bits = (usize::BITS - (maze.size() - 1).leading_zeros()).max(1);
            offsets.push(at);
            masks.push((1u64 << bits) - 1);
            at += bits;
        }
        assert!(
            at <= 64,
            "{} mazes need {at} bits, more than a u64 holds",
            mazes.len()
        );

        // Every single maze, and every pair that fits: pairs are what make the
        // heuristic sharp, since they price the conflict between two robots
        // needing different letters at the same moment.
        let mut patterns = Vec::new();
        for i in 0..mazes.len() {
            patterns.extend(Pattern::build(mazes, vec![i]));
            for j in (i + 1)..mazes.len() {
                patterns.extend(Pattern::build(mazes, vec![i, j]));
            }
        }
        Broadcast {
            mazes,
            offsets,
            masks,
            patterns,
        }
    }

    fn pack(&self, cells: &[u16]) -> u64 {
        cells
            .iter()
            .zip(&self.offsets)
            .map(|(&c, &o)| (c as u64) << o)
            .fold(0, |a, b| a | b)
    }

    fn unpack(&self, state: u64) -> Vec<u16> {
        self.offsets
            .iter()
            .zip(&self.masks)
            .map(|(&o, &m)| ((state >> o) & m) as u16)
            .collect()
    }

    /// `None` when some maze cannot reach its shelter from here at all.
    fn estimate(&self, cells: &[u16]) -> Option<u32> {
        let mut best = 0;
        for pattern in &self.patterns {
            let d = pattern.lookup(cells);
            if d == UNREACHABLE {
                return None;
            }
            best = best.max(d);
        }
        Some(best)
    }

    fn apply(&self, cells: &[u16], letter: usize) -> Vec<u16> {
        cells
            .iter()
            .enumerate()
            .map(|(k, &c)| self.mazes[k].step[letter][c as usize])
            .collect()
    }

    /// Fewest broadcast instructions, with a witness word.
    fn solve(&self) -> (u64, Vec<u8>) {
        let start: Vec<u16> = self.mazes.iter().map(|m| m.start).collect();
        let goal = self.pack(&self.mazes.iter().map(|m| m.goal).collect::<Vec<_>>());

        /// Ordered by `f`, smallest first, so the heap pops the best candidate.
        struct Step {
            f: u32,
            g: u32,
            state: u64,
        }
        impl PartialEq for Step {
            fn eq(&self, other: &Self) -> bool {
                (self.f, self.g) == (other.f, other.g)
            }
        }
        impl Eq for Step {}
        impl Ord for Step {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                other.f.cmp(&self.f).then_with(|| other.g.cmp(&self.g))
            }
        }
        impl PartialOrd for Step {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }

        let begin = self.pack(&start);
        let h0 = self
            .estimate(&start)
            .expect("every robot must be able to reach its shelter");
        let mut best: std::collections::HashMap<u64, u32> =
            std::collections::HashMap::from([(begin, 0)]);
        let mut came: std::collections::HashMap<u64, (u64, u8)> = std::collections::HashMap::new();
        let mut heap = std::collections::BinaryHeap::from([Step {
            f: h0,
            g: 0,
            state: begin,
        }]);

        while let Some(Step { g, state, .. }) = heap.pop() {
            if state == goal {
                let mut word = Vec::new();
                let mut at = state;
                while let Some(&(prev, letter)) = came.get(&at) {
                    word.push(letter);
                    at = prev;
                }
                word.reverse();
                return (g as u64, word);
            }
            if best.get(&state).is_some_and(|&seen| g > seen) {
                continue; // a cheaper route to this state was already expanded
            }
            let cells = self.unpack(state);
            for (letter, &name) in MOVE_NAMES.iter().enumerate() {
                let next = self.apply(&cells, letter);
                let packed = self.pack(&next);
                let g2 = g + 1;
                if best.get(&packed).is_some_and(|&seen| g2 >= seen) {
                    continue;
                }
                let Some(h) = self.estimate(&next) else {
                    continue; // a robot has stranded itself
                };
                best.insert(packed, g2);
                came.insert(packed, (state, name));
                heap.push(Step {
                    f: g2 + h,
                    g: g2,
                    state: packed,
                });
            }
        }
        panic!("no instruction sequence shelters every robot in this region");
    }
}

impl Region<'_> {
    /// Each robot's corridor, as an automaton over the instruction alphabet.
    fn mazes(&self) -> Vec<Maze> {
        let label = self.components();
        let groups = label.iter().flatten().copied().max().map_or(0, |m| m + 1);
        let mut cells: Vec<Vec<(usize, usize)>> = vec![Vec::new(); groups];
        for r in 0..self.height {
            for c in 0..self.width {
                if let Some(group) = label[self.idx(r, c)] {
                    cells[group].push((r, c));
                }
            }
        }

        let mut mazes = Vec::new();
        for group in cells {
            let robots: Vec<(usize, usize)> = group
                .iter()
                .copied()
                .filter(|&(r, c)| self.rows[r][c] == ROBOT)
                .collect();
            if robots.is_empty() {
                continue; // a corridor with no robot cannot constrain the word
            }
            assert_eq!(
                robots.len(),
                1,
                "broadcast moves every robot at once, so two in one corridor \
                 could collide; this solver assumes they cannot"
            );
            let shelters: Vec<(usize, usize)> = group
                .iter()
                .copied()
                .filter(|&(r, c)| self.rows[r][c] == SHELTER)
                .collect();
            assert_eq!(
                shelters.len(),
                1,
                "corridor offers {} shelters, so its automaton would need \
                 several accepting states",
                shelters.len()
            );

            let index: std::collections::HashMap<(usize, usize), u16> = group
                .iter()
                .enumerate()
                .map(|(i, &p)| (p, i as u16))
                .collect();
            let mut step = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
            for (letter, &(dr, dc)) in MOVES.iter().enumerate() {
                step[letter] = group
                    .iter()
                    .map(|&(r, c)| {
                        let here = index[&(r, c)];
                        let (rr, cc) = (r as i64 + dr, c as i64 + dc);
                        if rr < 0 || cc < 0 {
                            return here;
                        }
                        // Anything outside this corridor is a crystal: the
                        // corridor is a maximal patch of open tiles.
                        *index.get(&(rr as usize, cc as usize)).unwrap_or(&here)
                    })
                    .collect();
            }
            mazes.push(Maze {
                step,
                start: index[&robots[0]],
                goal: index[&shelters[0]],
            });
        }
        assert!(!mazes.is_empty(), "region holds no robots");
        mazes
    }

    /// Fewest broadcast instructions to shelter every robot in this region.
    fn fewest_broadcasts(&self) -> u64 {
        let mazes = self.mazes();
        Broadcast::new(&mazes).solve().0
    }
}

fn part2(input: &str) -> impl std::fmt::Display {
    Region::parse_all(input)
        .iter()
        .map(|region| region.fewest_broadcasts())
        .product::<u64>()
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

    /// The puzzle's three worked regions, copied from the page.
    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    // ---- parsing ----

    #[test]
    fn regions_split_on_blank_lines() {
        let regions = Region::parse_all(EXAMPLE);
        assert_eq!(regions.len(), 3);
        assert_eq!(
            regions
                .iter()
                .map(|r| (r.height, r.width))
                .collect::<Vec<_>>(),
            [(7, 19), (7, 25), (9, 25)]
        );
        assert_eq!(
            regions
                .iter()
                .map(|r| (r.find(ROBOT).len(), r.find(SHELTER).len()))
                .collect::<Vec<_>>(),
            [(3, 3), (4, 4), (3, 3)]
        );
    }

    #[test]
    #[should_panic(expected = "ragged")]
    fn ragged_regions_are_rejected() {
        Region::parse_all("###\n#@#S\n###");
    }

    #[test]
    #[should_panic(expected = "a region cannot be empty")]
    fn empty_input_is_rejected() {
        Region::parse_all("\n\n");
    }

    // ---- distances ----

    #[test]
    fn the_published_paths_have_the_published_lengths() {
        // "The leftmost robot can move to a shelter in 8 instructions", etc.
        let regions = Region::parse_all(EXAMPLE);
        let first = &regions[0];
        let costs = first.costs();
        // Each robot reaches exactly one shelter here, so the row maxima are
        // the quoted 8 / 8 / 12.
        let reachable: Vec<Vec<u64>> = costs
            .iter()
            .map(|row| row.iter().filter_map(|&c| c).collect())
            .collect();
        assert_eq!(reachable, [[8], [8], [12]]);
    }

    #[test]
    fn crystals_are_impassable_and_shelters_are_not() {
        let region = &Region::parse_all("#####\n#@#S#\n#...#\n#####")[0];
        // Straight line is blocked, so the robot must go round: down, right,
        // right, up = 4.
        assert_eq!(region.costs(), [[Some(4)]]);
    }

    // ---- the assignment ----

    #[test]
    fn nearest_shelter_each_is_not_the_answer() {
        // Both robots are nearest to shelter 0; one must take the far one.
        // Greedy "everyone takes their nearest" would say 1 + 1 = 2, which
        // double-books shelter 0. The real optimum is 2 + 1 = 3.
        let costs = vec![vec![Some(1), Some(2)], vec![Some(1), Some(100)]];
        assert_eq!(min_total(&costs), Some(3));
    }

    #[test]
    fn assignment_beats_greedy_on_a_three_way_clash() {
        let costs = vec![
            vec![Some(1), Some(2), Some(9)],
            vec![Some(1), Some(3), Some(4)],
            vec![Some(1), Some(9), Some(5)],
        ];
        // Greedy, taking each robot's nearest free shelter in row order:
        // 1 + 3 + 5 = 9. The optimum gives up the first robot's favourite:
        // 2 + 4 + 1 = 7.
        assert_eq!(min_total(&costs), Some(7));
        assert_eq!(brute_force(&costs), Some(7));
    }

    /// Independent reference: plain backtracking over every robot-to-shelter
    /// choice, with no bitmask and no memoisation. Slow, but it shares no logic
    /// with `min_total`, so agreement is real evidence rather than a tautology.
    fn brute_force(costs: &[Vec<Option<u64>>]) -> Option<u64> {
        fn walk(costs: &[Vec<Option<u64>>], robot: usize, used: &mut [bool]) -> Option<u64> {
            if robot == costs.len() {
                return Some(0);
            }
            let mut best = None;
            for shelter in 0..used.len() {
                if used[shelter] {
                    continue;
                }
                let Some(step) = costs[robot][shelter] else {
                    continue;
                };
                used[shelter] = true;
                let rest = walk(costs, robot + 1, used);
                used[shelter] = false;
                if let Some(rest) = rest {
                    let total = rest + step;
                    if best.is_none_or(|b| total < b) {
                        best = Some(total);
                    }
                }
            }
            best
        }
        let shelters = costs.first().map_or(0, |r| r.len());
        walk(costs, 0, &mut vec![false; shelters])
    }

    #[test]
    fn dp_agrees_with_brute_force_on_many_matrices() {
        // A deterministic pseudo-random sweep: 4 robots, up to 5 shelters,
        // including unreachable entries, so both solvers meet dead ends.
        let mut seed = 0x2026_1210u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for case in 0..400 {
            let robots = 1 + (case % 4);
            let shelters = robots + (case % 2);
            let costs: Vec<Vec<Option<u64>>> = (0..robots)
                .map(|_| {
                    (0..shelters)
                        .map(|_| {
                            let r = next() % 10;
                            (r > 1).then_some(r) // ~20% unreachable
                        })
                        .collect()
                })
                .collect();
            assert_eq!(
                min_total(&costs),
                brute_force(&costs),
                "disagreement on {costs:?}"
            );
        }
    }

    #[test]
    fn spare_shelters_are_allowed() {
        let costs = vec![vec![Some(7), Some(3), Some(5)]];
        assert_eq!(min_total(&costs), Some(3));
    }

    #[test]
    fn an_unreachable_shelter_is_skipped_not_counted() {
        let costs = vec![vec![None, Some(4)], vec![Some(6), None]];
        assert_eq!(min_total(&costs), Some(10));
    }

    #[test]
    fn no_perfect_assignment_yields_none() {
        // Both robots can only reach shelter 0, which only one may occupy.
        let costs = vec![vec![Some(1), None], vec![Some(1), None]];
        assert_eq!(min_total(&costs), None);
    }

    #[test]
    #[should_panic(expected = "cannot shelter")]
    fn more_robots_than_shelters_is_rejected() {
        min_total(&[vec![Some(1)], vec![Some(1)]]);
    }

    // ---- the guard that the cost model depends on ----

    #[test]
    #[should_panic(expected = "two robots share one connected region")]
    fn two_robots_in_one_corridor_are_refused() {
        // A single corridor with both robots and both shelters: giving way
        // costs moves that independent shortest paths do not price.
        let region = &Region::parse_all("######\n#@@SS#\n######")[0];
        region.fewest_instructions();
    }

    #[test]
    #[should_panic(expected = "robots but")]
    fn unequal_robots_and_shelters_are_refused() {
        let region = &Region::parse_all("#####\n#@.@#\n#.S.#\n#####")[0];
        region.fewest_instructions();
    }

    // ---- the worked examples ----

    #[test]
    fn each_example_region_matches_the_published_minimum() {
        let totals: Vec<u64> = Region::parse_all(EXAMPLE)
            .iter()
            .map(|r| r.fewest_instructions())
            .collect();
        assert_eq!(totals, [28, 36, 48]);
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE).to_string(), "48384");
        assert_eq!(28u64 * 36 * 48, 48384);
    }

    // ---- the real input ----

    fn real_input() -> String {
        aoc::input!()
    }

    #[test]
    fn real_input_is_five_rectangular_regions_with_matching_counts() {
        let input = real_input();
        let regions = Region::parse_all(&input);
        assert_eq!(regions.len(), 5);
        let shape: Vec<(usize, usize, usize)> = regions
            .iter()
            .map(|r| (r.height, r.width, r.find(ROBOT).len()))
            .collect();
        assert_eq!(
            shape,
            [
                (9, 33, 4),
                (7, 73, 12),
                (9, 41, 5),
                (17, 49, 3),
                (49, 97, 2)
            ]
        );
        for r in &regions {
            assert_eq!(r.find(ROBOT).len(), r.find(SHELTER).len());
        }
    }

    /// Every occupied corridor holds exactly one robot and one shelter, on the
    /// real input as on all three examples. That is why the collision rule
    /// never bites here: robots in different corridors can never meet. Recorded
    /// as a measured fact, since the solver only *requires* the weaker "at most
    /// one robot per corridor".
    #[test]
    fn every_occupied_corridor_holds_one_robot_and_one_shelter() {
        for src in [EXAMPLE, real_input().as_str()] {
            for region in Region::parse_all(src) {
                let label = region.components();
                let mut census = std::collections::HashMap::new();
                for (r, c) in region.find(ROBOT) {
                    census
                        .entry(label[region.idx(r, c)].expect("open"))
                        .or_insert((0, 0))
                        .0 += 1;
                }
                for (r, c) in region.find(SHELTER) {
                    census
                        .entry(label[region.idx(r, c)].expect("open"))
                        .or_insert((0, 0))
                        .1 += 1;
                }
                assert!(
                    census
                        .values()
                        .all(|&(robots, shelters)| robots == 1 && shelters == 1),
                    "expected one robot and one shelter per occupied corridor, got {:?}",
                    census.values().collect::<Vec<_>>()
                );
            }
        }
    }

    /// Because each robot can reach exactly one shelter, the assignment is
    /// forced and the optimum equals the plain sum of distances. Pinned so that
    /// an input which *does* offer choices is visibly a different case rather
    /// than silently taking a different path through the same code.
    #[test]
    fn the_real_assignment_is_forced() {
        for region in Region::parse_all(&real_input()) {
            let costs = region.costs();
            for row in &costs {
                assert_eq!(
                    row.iter().filter(|c| c.is_some()).count(),
                    1,
                    "a robot with a choice of shelters would exercise the matching"
                );
            }
            let forced: u64 = costs
                .iter()
                .map(|row| row.iter().flatten().min().copied().expect("reachable"))
                .sum();
            assert_eq!(region.fewest_instructions(), forced);
        }
    }

    // ---- part 2: broadcast mode ----

    /// The puzzle's three witness sequences, copied from the page.
    const PUBLISHED_WORDS: [&str; 3] = [
        "RRRRDLLLLDDDDRRUURRDD",
        "DDRRRRDDLLDRDRRR",
        "RRRLDLLDDDDRRDDRRRRUULLLUURRRRDDDD",
    ];

    /// Run a word through a region and report where each robot ends up.
    fn broadcast(mazes: &[Maze], word: &str) -> Vec<u16> {
        let mut cells: Vec<u16> = mazes.iter().map(|m| m.start).collect();
        for ch in word.bytes() {
            let letter = MOVE_NAMES.iter().position(|&n| n == ch).expect("UDLR");
            cells = cells
                .iter()
                .enumerate()
                .map(|(k, &c)| mazes[k].step[letter][c as usize])
                .collect();
        }
        cells
    }

    fn all_sheltered(mazes: &[Maze], cells: &[u16]) -> bool {
        mazes.iter().zip(cells).all(|(m, &c)| m.goal == c)
    }

    /// Independent reference: plain forward BFS over the product of the chosen
    /// mazes, with no heuristic and no pattern database. Only viable on small
    /// products, but it shares nothing with `Broadcast::solve`.
    fn bfs_reference(mazes: &[Maze], pick: &[usize], cap: usize) -> Option<u64> {
        let chosen: Vec<&Maze> = pick.iter().map(|&k| &mazes[k]).collect();
        let pack = |cells: &[u16]| -> u64 {
            let mut at = 0u32;
            let mut out = 0u64;
            for (i, m) in chosen.iter().enumerate() {
                let bits = (usize::BITS - (m.size() - 1).leading_zeros()).max(1);
                out |= (cells[i] as u64) << at;
                at += bits;
            }
            out
        };
        let start: Vec<u16> = chosen.iter().map(|m| m.start).collect();
        let goal: Vec<u16> = chosen.iter().map(|m| m.goal).collect();
        if start == goal {
            return Some(0);
        }
        let mut seen = std::collections::HashSet::from([pack(&start)]);
        let mut frontier = vec![start];
        let mut depth = 0u64;
        while !frontier.is_empty() {
            depth += 1;
            let mut next = Vec::new();
            for cells in &frontier {
                for letter in 0..4 {
                    let moved: Vec<u16> = chosen
                        .iter()
                        .enumerate()
                        .map(|(i, m)| m.step[letter][cells[i] as usize])
                        .collect();
                    if seen.insert(pack(&moved)) {
                        if moved == goal {
                            return Some(depth);
                        }
                        next.push(moved);
                    }
                }
            }
            frontier = next;
            if seen.len() > cap {
                return None;
            }
        }
        None
    }

    #[test]
    fn a_blocked_instruction_leaves_a_robot_where_it_was() {
        // Robot at the left end of a two-cell corridor: U, L and D are walls.
        let region = &Region::parse_all("####\n#@S#\n####")[0];
        let mazes = region.mazes();
        let m = &mazes[0];
        assert_eq!(m.size(), 2);
        assert_eq!(m.step[0][m.start as usize], m.start, "up is blocked");
        assert_eq!(m.step[1][m.start as usize], m.start, "down is blocked");
        assert_eq!(m.step[2][m.start as usize], m.start, "left is blocked");
        assert_eq!(m.step[3][m.start as usize], m.goal, "right reaches shelter");
        // And a robot in the shelter leaves it if told to move again.
        assert_eq!(m.step[2][m.goal as usize], m.start, "shelters do not hold");
    }

    #[test]
    fn the_published_words_shelter_everyone_and_none_is_shorter_than_claimed() {
        for (region, word) in Region::parse_all(EXAMPLE).iter().zip(PUBLISHED_WORDS) {
            let mazes = region.mazes();
            assert!(
                all_sheltered(&mazes, &broadcast(&mazes, word)),
                "published word {word} should shelter everyone"
            );
            for cut in 0..word.len() {
                assert!(
                    !all_sheltered(&mazes, &broadcast(&mazes, &word[..cut])),
                    "a {cut}-instruction prefix of {word} already succeeded"
                );
            }
        }
    }

    #[test]
    fn each_example_region_matches_the_published_broadcast_minimum() {
        let totals: Vec<u64> = Region::parse_all(EXAMPLE)
            .iter()
            .map(|r| r.fewest_broadcasts())
            .collect();
        assert_eq!(totals, [21, 16, 34]);
        // The published words are optimal, not merely valid.
        assert_eq!(
            totals,
            PUBLISHED_WORDS
                .iter()
                .map(|w| w.len() as u64)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE).to_string(), "11424");
        assert_eq!(21u64 * 16 * 34, 11424);
    }

    #[test]
    fn astar_agrees_with_plain_bfs_on_the_examples() {
        for region in Region::parse_all(EXAMPLE) {
            let mazes = region.mazes();
            let all: Vec<usize> = (0..mazes.len()).collect();
            assert_eq!(
                Some(region.fewest_broadcasts()),
                bfs_reference(&mazes, &all, 2_000_000),
                "heuristic search and plain BFS must agree"
            );
        }
    }

    #[test]
    fn the_heuristic_never_overestimates() {
        // Admissibility is what makes A* exact, so check it directly: no
        // pattern may claim more than the true optimum from the start.
        for region in Region::parse_all(EXAMPLE) {
            let mazes = region.mazes();
            let search = Broadcast::new(&mazes);
            let truth = region.fewest_broadcasts() as u32;
            let start: Vec<u16> = mazes.iter().map(|m| m.start).collect();
            for pattern in &search.patterns {
                let claim = pattern.lookup(&start);
                assert!(
                    claim <= truth,
                    "pattern over {:?} claims {claim} > true {truth}",
                    pattern.members
                );
            }
            assert!(search.estimate(&start).expect("solvable") <= truth);
        }
    }

    #[test]
    fn a_witness_word_of_exactly_the_reported_length_exists() {
        for src in [EXAMPLE, real_input().as_str()] {
            for region in Region::parse_all(src) {
                let mazes = region.mazes();
                let (cost, word) = Broadcast::new(&mazes).solve();
                assert_eq!(cost, word.len() as u64, "cost must match the word");
                let text = String::from_utf8(word).expect("UDLR only");
                assert!(
                    all_sheltered(&mazes, &broadcast(&mazes, &text)),
                    "the reported word does not actually shelter everyone"
                );
            }
        }
    }

    /// The optimality proof, independent of the pattern database and A*.
    ///
    /// A word that shelters every robot also shelters any subset of them, so a
    /// subset's exact optimum is a lower bound on the region's. For each real
    /// region there is a subset whose plain-BFS optimum already equals the
    /// reported answer -- which, with the verified witness word above, pins the
    /// answer exactly from both sides.
    #[test]
    fn a_maze_subset_proves_each_real_region_optimal() {
        // Maze indices only -- never the answers themselves.
        let proofs: [&[usize]; 5] = [
            &[0, 2, 3],
            &[0, 4, 5, 6, 9],
            &[1, 2, 3, 4],
            &[0, 1, 2],
            &[0, 1],
        ];
        let input = real_input();
        for (region, pick) in Region::parse_all(&input).iter().zip(proofs) {
            let mazes = region.mazes();
            let reported = region.fewest_broadcasts();
            let lower = bfs_reference(&mazes, pick, 4_000_000)
                .expect("the proving subset must be searchable");
            assert_eq!(
                lower, reported,
                "subset {pick:?} bounds the region at {lower}, but A* reported {reported}"
            );
        }
    }

    #[test]
    fn real_product_needs_64_bits_and_survives_a_recount() {
        let input = real_input();
        let regions = Region::parse_all(&input);
        let totals: Vec<u64> = regions.iter().map(|r| r.fewest_instructions()).collect();
        let product: u64 = totals.iter().product();
        assert!(product > u32::MAX as u64, "a u32 product would wrap");
        assert!(totals.iter().all(|&t| t > 0), "no region is free");
        // Recount the product a different way than `part1` does.
        let folded = totals.iter().fold(1u64, |acc, &t| {
            acc.checked_mul(t).expect("product must not overflow")
        });
        assert_eq!(part1(&input).to_string(), folded.to_string());
    }
}
