//! Advent of Code 2026 - Day 12
//! https://adventofcode.com/2026/day/12

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// Recursive expansions to perform before deploying every room in mundane mode.
const EXPANSIONS: usize = 8;
/// The workshop is a single recursive deployment of this room.
const START: u8 = b'T';

const NORTH: usize = 0;
const EAST: usize = 1;
const SOUTH: usize = 2;
const WEST: usize = 3;
const SIDES: usize = 4;

/// Unreachable. Distances are step counts on a finite map, so a real one never
/// comes near this, and saturating arithmetic keeps it absorbing.
const INF: u64 = u64::MAX;

fn plus(a: u64, b: u64) -> u64 {
    if a == INF || b == INF {
        INF
    } else {
        a + b
    }
}

/// The schematic: every room type's recursive and mundane diagram.
struct Schematic {
    /// Side length of every diagram. Odd, so each wall has a centre cell.
    n: usize,
    names: Vec<u8>,
    /// Room name -> compact index, `NONE` for a name the schematic never defines.
    slot: [u8; 256],
    /// Per type, the `n * n` grid of child room types, already resolved to indices.
    recursive: Vec<Vec<u8>>,
    /// Per type, the `n * n` grid of open cells.
    mundane: Vec<Vec<bool>>,
}

const NONE: u8 = u8::MAX;

impl Schematic {
    fn types(&self) -> usize {
        self.names.len()
    }

    fn mid(&self) -> usize {
        self.n / 2
    }

    fn slot_of(&self, name: u8) -> usize {
        let s = self.slot[name as usize];
        assert_ne!(s, NONE, "schematic defines no room {:?}", name as char);
        s as usize
    }

    /// The four wall openings, as cells of a mundane diagram, in side order.
    fn port_cells(&self) -> [(usize, usize); SIDES] {
        let (n, mid) = (self.n, self.mid());
        [(0, mid), (mid, n - 1), (n - 1, mid), (mid, 0)]
    }
}

fn parse(input: &str) -> Schematic {
    let mut blocks: Vec<(u8, Vec<&str>)> = Vec::new();
    for line in aoc::lines(input) {
        if let Some(rest) = line.strip_prefix("Room \"") {
            let bytes = rest.as_bytes();
            assert!(
                bytes.len() == 3 && bytes[0].is_ascii_graphic() && &rest[1..] == "\":",
                "malformed room header: {line:?}"
            );
            blocks.push((bytes[0], Vec::new()));
        } else if !line.trim().is_empty() {
            let (_, diagram) = blocks
                .last_mut()
                .expect("diagram line before any room header");
            diagram.push(line);
        }
    }
    assert!(!blocks.is_empty(), "schematic defines no rooms");

    // Each room contributes two square diagrams of the same side length.
    let n = blocks[0].1.len() / 2;
    assert!(
        n > 0 && n % 2 == 1,
        "diagram side {n} must be odd and non-zero"
    );

    let mut slot = [NONE; 256];
    let mut names = Vec::new();
    for (name, _) in &blocks {
        assert_eq!(
            slot[*name as usize], NONE,
            "room {:?} defined twice",
            *name as char
        );
        slot[*name as usize] = u8::try_from(names.len()).expect("too many room types");
        names.push(*name);
    }

    let mut recursive = Vec::with_capacity(blocks.len());
    let mut mundane = Vec::with_capacity(blocks.len());
    for (name, diagram) in &blocks {
        assert_eq!(
            diagram.len(),
            2 * n,
            "room {:?} has {} diagram rows, expected {}",
            *name as char,
            diagram.len(),
            2 * n
        );
        assert!(
            diagram.iter().all(|row| row.len() == n),
            "room {:?} has a non-square diagram",
            *name as char
        );
        let mut rec = Vec::with_capacity(n * n);
        for row in &diagram[..n] {
            for b in row.bytes() {
                let s = slot[b as usize];
                assert_ne!(
                    s, NONE,
                    "room {:?} deploys undefined room {:?}",
                    *name as char, b as char
                );
                rec.push(s);
            }
        }
        let mut mun = Vec::with_capacity(n * n);
        for row in &diagram[n..] {
            for b in row.bytes() {
                assert!(
                    b == b'#' || b == b'.',
                    "room {:?} has {:?} in its mundane diagram",
                    *name as char,
                    b as char
                );
                mun.push(b == b'.');
            }
        }
        recursive.push(rec);
        mundane.push(mun);
    }

    let sch = Schematic {
        n,
        names,
        slot,
        recursive,
        mundane,
    };
    sch.assert_single_centred_openings();
    sch
}

impl Schematic {
    /// The whole reduction to a grid of rooms rests on this: every mundane room
    /// has exactly one opening per side, at the side's centre. Because the
    /// tiling is aligned, two neighbouring rooms then always meet opening to
    /// opening, so a room is fully described by four ports.
    fn assert_single_centred_openings(&self) {
        let (n, mid) = (self.n, self.mid());
        for (t, open) in self.mundane.iter().enumerate() {
            let name = self.names[t] as char;
            let sides = [
                ("north", (0..n).map(|j| open[j]).collect::<Vec<_>>()),
                ("east", (0..n).map(|i| open[i * n + n - 1]).collect()),
                ("south", (0..n).map(|j| open[(n - 1) * n + j]).collect()),
                ("west", (0..n).map(|i| open[i * n]).collect()),
            ];
            for (side, cells) in sides {
                let openings: Vec<usize> = cells
                    .iter()
                    .enumerate()
                    .filter(|(_, &o)| o)
                    .map(|(i, _)| i)
                    .collect();
                assert_eq!(
                    openings,
                    [mid],
                    "room {name:?} {side} wall must have exactly one opening, at the centre"
                );
            }
        }
    }
}

/// Everything a block contributes to the level above it.
///
/// A block is only ever entered or left through the four openings at the
/// centres of its sides, so these few numbers replace the whole sub-map.
#[derive(Clone)]
struct Summary {
    /// Steps between the block's own side-centre ports, staying inside it.
    port: [[u64; SIDES]; SIDES],
    /// Steps from any opening on the block's left edge to each centre port.
    left_in: [u64; SIDES],
    /// Steps from each centre port to any opening on the block's right edge.
    right_out: [u64; SIDES],
    /// Steps from any left-edge opening to any right-edge opening.
    across: u64,
}

/// Level 0: a single mundane room, measured by flood fill over its own cells.
fn base(sch: &Schematic) -> Vec<Summary> {
    let n = sch.n;
    let cells = sch.port_cells();
    (0..sch.types())
        .map(|t| {
            let open = &sch.mundane[t];
            let mut port = [[INF; SIDES]; SIDES];
            for (p, &(sy, sx)) in cells.iter().enumerate() {
                let mut dist = vec![INF; n * n];
                dist[sy * n + sx] = 0;
                let mut queue = VecDeque::from([(sy, sx)]);
                while let Some((y, x)) = queue.pop_front() {
                    let step = dist[y * n + x] + 1;
                    for (ny, nx) in neighbours(y, x, n) {
                        if open[ny * n + nx] && dist[ny * n + nx] == INF {
                            dist[ny * n + nx] = step;
                            queue.push_back((ny, nx));
                        }
                    }
                }
                for (q, &(ty, tx)) in cells.iter().enumerate() {
                    port[p][q] = dist[ty * n + tx];
                }
            }
            // A lone room's left edge *is* its west opening, and likewise east.
            Summary {
                left_in: port[WEST],
                right_out: [
                    port[NORTH][EAST],
                    port[EAST][EAST],
                    port[SOUTH][EAST],
                    port[WEST][EAST],
                ],
                across: port[WEST][EAST],
                port,
            }
        })
        .collect()
}

fn neighbours(y: usize, x: usize, n: usize) -> impl Iterator<Item = (usize, usize)> {
    [
        (y.wrapping_sub(1), x),
        (y + 1, x),
        (y, x.wrapping_sub(1)),
        (y, x + 1),
    ]
    .into_iter()
    .filter(move |&(a, b)| a < n && b < n)
}

/// One level up: summarise an `n * n` arrangement of already-summarised blocks.
fn compose(sch: &Schematic, child: &[Summary]) -> Vec<Summary> {
    let (n, mid) = (sch.n, sch.mid());
    let inner = n * n * SIDES;
    let (src, snk) = (inner, inner + 1);
    let nid = |i: usize, j: usize, p: usize| (i * n + j) * SIDES + p;

    (0..sch.types())
        .map(|t| {
            let grid = &sch.recursive[t];
            let mut adj: Vec<Vec<(usize, u64)>> = vec![Vec::new(); inner + 2];
            for i in 0..n {
                for j in 0..n {
                    let s = &child[grid[i * n + j] as usize];
                    for p in 0..SIDES {
                        for q in 0..SIDES {
                            if p != q && s.port[p][q] != INF {
                                adj[nid(i, j, p)].push((nid(i, j, q), s.port[p][q]));
                            }
                        }
                        // The front door is any opening in the map's leftmost
                        // column, which is every left-edge room's west port.
                        if j == 0 && s.left_in[p] != INF {
                            adj[src].push((nid(i, j, p), s.left_in[p]));
                        }
                        if j == n - 1 && s.right_out[p] != INF {
                            adj[nid(i, j, p)].push((snk, s.right_out[p]));
                        }
                    }
                    // Neighbouring blocks meet centre to centre: one step.
                    if j + 1 < n {
                        adj[nid(i, j, EAST)].push((nid(i, j + 1, WEST), 1));
                        adj[nid(i, j + 1, WEST)].push((nid(i, j, EAST), 1));
                    }
                    if i + 1 < n {
                        adj[nid(i, j, SOUTH)].push((nid(i + 1, j, NORTH), 1));
                        adj[nid(i + 1, j, NORTH)].push((nid(i, j, SOUTH), 1));
                    }
                }
            }
            assert_non_centre_openings_are_dead_ends(&adj, n, inner);

            let block = [
                nid(0, mid, NORTH),
                nid(mid, n - 1, EAST),
                nid(n - 1, mid, SOUTH),
                nid(mid, 0, WEST),
            ];
            let mut port = [[INF; SIDES]; SIDES];
            let mut right_out = [INF; SIDES];
            for (p, &from) in block.iter().enumerate() {
                let dist = dijkstra(&adj, from);
                for (q, &to) in block.iter().enumerate() {
                    port[p][q] = dist[to];
                }
                right_out[p] = dist[snk];
            }
            let dist = dijkstra(&adj, src);
            Summary {
                port,
                left_in: [
                    dist[block[0]],
                    dist[block[1]],
                    dist[block[2]],
                    dist[block[3]],
                ],
                right_out,
                across: dist[snk],
            }
        })
        .collect()
}

/// Wiring siblings centre to centre would only be an upper bound in general: a
/// level-`k` block's side carries `n^k` openings, not one. It is exact here
/// because every non-centre boundary opening is a dead end -- a path entering
/// one cannot reach any other boundary opening, so it can never cut a corner.
/// That is cheap to check, so check it at every level instead of assuming it.
fn assert_non_centre_openings_are_dead_ends(adj: &[Vec<(usize, u64)>], n: usize, inner: usize) {
    let mid = n / 2;
    let nid = |i: usize, j: usize, p: usize| (i * n + j) * SIDES + p;
    let centres = [
        nid(0, mid, NORTH),
        nid(mid, n - 1, EAST),
        nid(n - 1, mid, SOUTH),
        nid(mid, 0, WEST),
    ];
    let mut boundary = vec![false; inner];
    for k in 0..n {
        boundary[nid(0, k, NORTH)] = true;
        boundary[nid(n - 1, k, SOUTH)] = true;
        boundary[nid(k, 0, WEST)] = true;
        boundary[nid(k, n - 1, EAST)] = true;
    }

    let mut seen = vec![false; inner];
    for start in 0..inner {
        if !boundary[start] || centres.contains(&start) {
            continue;
        }
        seen.iter_mut().for_each(|s| *s = false);
        seen[start] = true;
        let mut queue = VecDeque::from([start]);
        while let Some(u) = queue.pop_front() {
            for &(v, _) in &adj[u] {
                // Skip the virtual source and sink; they are not real cells.
                if v < inner && !seen[v] {
                    seen[v] = true;
                    queue.push_back(v);
                }
            }
        }
        for other in 0..inner {
            assert!(
                !(other != start && boundary[other] && seen[other]),
                "boundary opening {start} is not a dead end: it reaches {other}, \
                 so centre-to-centre composition would miss a shorter path"
            );
        }
    }
}

fn dijkstra(adj: &[Vec<(usize, u64)>], from: usize) -> Vec<u64> {
    let mut dist = vec![INF; adj.len()];
    dist[from] = 0;
    let mut heap = BinaryHeap::from([Reverse((0u64, from))]);
    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] {
            continue;
        }
        for &(v, w) in &adj[u] {
            let next = plus(d, w);
            if next < dist[v] {
                dist[v] = next;
                heap.push(Reverse((next, v)));
            }
        }
    }
    dist
}

/// Fewest steps from any opening in the leftmost column of the fully expanded
/// map to any opening in the rightmost column.
fn fewest_steps(sch: &Schematic, expansions: usize, start: u8) -> u64 {
    let mut summary = base(sch);
    // `expansions` expansions leave n^(expansions+1) rooms per side, so the
    // single mundane room is composed one more time than that.
    for _ in 0..=expansions {
        summary = compose(sch, &summary);
    }
    let across = summary[sch.slot_of(start)].across;
    assert_ne!(across, INF, "the receiving department is unreachable");
    across
}

fn part1(input: &str) -> impl std::fmt::Display {
    fewest_steps(&parse(input), EXPANSIONS, START)
}

/// The last day has no second puzzle: the final star is free.
fn part2(_input: &str) -> impl std::fmt::Display {
    "free star"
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

    fn real_input() -> String {
        aoc::input(env!("CARGO_MANIFEST_DIR"))
    }

    const EXAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

    /// An exhaustive reference model, used only by tests. It lays out every one
    /// of the `n^(k+1)` rooms per side and allows *every* crossing between
    /// neighbours, so it cannot share the hierarchy's centre-only assumption.
    fn exhaustive_port_graph(sch: &Schematic, start: u8, expansions: usize) -> u64 {
        let n = sch.n;
        let rooms = &base(sch);
        let mut grid = sch.recursive[sch.slot_of(start)].clone();
        let mut side = n;
        for _ in 0..expansions {
            let wide = side * n;
            let mut next = vec![0u8; wide * wide];
            for i in 0..side {
                for j in 0..side {
                    let child = &sch.recursive[grid[i * side + j] as usize];
                    for y in 0..n {
                        for x in 0..n {
                            next[(i * n + y) * wide + j * n + x] = child[y * n + x];
                        }
                    }
                }
            }
            grid = next;
            side = wide;
        }

        let nodes = side * side * SIDES;
        let mut dist = vec![INF; nodes];
        let mut heap = BinaryHeap::new();
        for i in 0..side {
            let w = (i * side) * SIDES + WEST;
            dist[w] = 0;
            heap.push(Reverse((0u64, w)));
        }
        while let Some(Reverse((d, u))) = heap.pop() {
            if d > dist[u] {
                continue;
            }
            let (room, port) = (u / SIDES, u % SIDES);
            let (i, j) = (room / side, room % side);
            if port == EAST && j == side - 1 {
                return d;
            }
            // At most three ports inside this room, plus one wall crossing.
            let mut edges = [(0usize, 0u64); SIDES + 1];
            let mut count = 0;
            let table = &rooms[grid[room] as usize].port;
            for q in 0..SIDES {
                if q != port && table[port][q] != INF {
                    edges[count] = (room * SIDES + q, table[port][q]);
                    count += 1;
                }
            }
            let crossing = match port {
                EAST if j + 1 < side => Some((room + 1) * SIDES + WEST),
                WEST if j > 0 => Some((room - 1) * SIDES + EAST),
                SOUTH if i + 1 < side => Some((room + side) * SIDES + NORTH),
                NORTH if i > 0 => Some((room - side) * SIDES + SOUTH),
                _ => None,
            };
            if let Some(v) = crossing {
                edges[count] = (v, 1);
                count += 1;
            }
            for &(v, w) in &edges[..count] {
                let next = plus(d, w);
                if next < dist[v] {
                    dist[v] = next;
                    heap.push(Reverse((next, v)));
                }
            }
        }
        INF
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE).to_string(), "19472200");
    }

    #[test]
    fn the_example_matches_every_published_expansion_depth() {
        // The 25x25 map in the statement, then the deeper maps it describes.
        let sch = parse(EXAMPLE);
        assert_eq!(fewest_steps(&sch, 0, START), 40);
        assert_eq!(fewest_steps(&sch, 8, START), 19_472_200);
    }

    #[test]
    fn the_hierarchy_agrees_with_an_exhaustive_model_on_the_example() {
        let sch = parse(EXAMPLE);
        for k in 0..=3 {
            assert_eq!(
                fewest_steps(&sch, k, START),
                exhaustive_port_graph(&sch, START, k),
                "depth {k}"
            );
        }
    }

    #[test]
    fn the_hierarchy_agrees_with_an_exhaustive_model_on_the_real_input() {
        // Depth 1 is the first level where centre-only wiring could have lost a
        // shortcut, so this is the test that earns the whole method.
        let sch = parse(&real_input());
        for k in 0..=1 {
            assert_eq!(
                fewest_steps(&sch, k, START),
                exhaustive_port_graph(&sch, START, k),
                "depth {k}"
            );
        }
    }

    #[test]
    fn every_room_has_one_centred_opening_per_side() {
        for text in [EXAMPLE, &real_input()] {
            let sch = parse(text);
            sch.assert_single_centred_openings(); // parse already did; be explicit
            assert_eq!(sch.n % 2, 1);
        }
    }

    #[test]
    fn rooms_really_do_contain_dead_end_pockets() {
        // If every room were fully connected inside, the dead-end invariant
        // would be vacuous and this method would deserve much more suspicion.
        let sch = parse(&real_input());
        let pockets = base(&sch)
            .iter()
            .filter(|s| s.port.iter().flatten().any(|&d| d == INF))
            .count();
        assert!(
            pockets > 0,
            "expected interior pockets, found none in {} room types",
            sch.types()
        );
    }

    #[test]
    fn each_expansion_scales_the_crossing_cost_by_a_steady_factor() {
        // A non-leaking shape check on the real ladder: the map widens by n per
        // level while the walk lengthens by a stable factor, so a composition
        // bug that dropped or doubled a level would show up here.
        let sch = parse(&real_input());
        let ladder: Vec<u64> = (0..=EXPANSIONS)
            .map(|k| fewest_steps(&sch, k, START))
            .collect();
        for pair in ladder.windows(2) {
            let ratio = pair[1] as f64 / pair[0] as f64;
            assert!(
                (29.0..31.0).contains(&ratio),
                "level ratio {ratio} outside the expected band"
            );
        }
        assert!(ladder.windows(2).all(|p| p[0] < p[1]), "ladder must grow");
    }

    #[test]
    fn the_answer_needs_sixty_four_bits() {
        let answer = fewest_steps(&parse(&real_input()), EXPANSIONS, START);
        assert!(answer > u64::from(u32::MAX), "would fit in u32");
        assert_ne!(answer, INF);
    }

    #[test]
    fn crossing_one_room_is_never_shorter_than_its_width() {
        let sch = parse(&real_input());
        for (t, s) in base(&sch).iter().enumerate() {
            let west_east = s.port[WEST][EAST];
            assert!(
                west_east == INF || west_east >= (sch.n - 1) as u64,
                "room {:?} crosses in {west_east} steps, under its width",
                sch.names[t] as char
            );
        }
    }

    #[test]
    #[should_panic(expected = "non-square diagram")]
    fn a_ragged_diagram_is_refused() {
        parse("Room \"A\":\n\nAAA\nAA\nAAA\n\n#.#\n...\n#.#\n");
    }

    #[test]
    #[should_panic(expected = "undefined room")]
    fn deploying_an_undefined_room_is_refused() {
        parse("Room \"A\":\n\nAAA\nAZA\nAAA\n\n#.#\n...\n#.#\n");
    }

    #[test]
    #[should_panic(expected = "exactly one opening")]
    fn a_wall_with_two_openings_is_refused() {
        parse("Room \"A\":\n\nAAA\nAAA\nAAA\n\n...\n...\n#.#\n");
    }

    #[test]
    fn part2_is_the_free_star() {
        assert_eq!(part2(EXAMPLE).to_string(), "free star");
    }
}
