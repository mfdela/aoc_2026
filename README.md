# Advent of Code 2026 — Rust

Cargo workspace, one crate per day, plus scripts to pull inputs and build.

## Setup

```sh
cp .env.example .env
# paste your adventofcode.com `session` cookie into .env
```

The cookie: log in at https://adventofcode.com, open DevTools →
Application/Storage → Cookies → `adventofcode.com` → copy the value of
`session`. Treat it like a password; `.env` is gitignored.

## Usage

```sh
./aoc start 1     # scaffold days/day01 + download its input
./aoc fetch 1     # (re)download input   -> days/day01/p1.txt, p2.txt
./aoc run 1       # build --release and run (auto-fetches if input missing)
./aoc check 1     # cargo check + clippy -D warnings
./aoc test 1      # cargo test -p day01
./aoc build 1     # cargo build --release -p day01
./aoc all         # build the whole workspace
```

`--debug` switches any build/run to the dev profile. Days accept `1`, `01`,
`day1` or `day01`.

Plain cargo works too: `cargo run --release -p day01`.

## Layout

```
aoc                  entry point (dispatcher)
scripts/
  common.sh          shared helpers, .env loader
  fetch_input.sh     input downloader
  new_day.sh         day scaffolder
  build_day.sh       build / run / check / test
crates/aoc/          shared helpers (input loading, parsing)
days/day01/
  Cargo.toml
  src/main.rs        part1() / part2() / example test
  p1.txt  p2.txt     inputs — gitignored
```

## Inputs

Advent of Code serves a single input per day, shared by both parts. The
fetcher writes it to `p1.txt` and mirrors it to `p2.txt`, so part 2 can be
edited independently (trimmed for debugging, say) without touching part 1.
Both are gitignored — AoC asks that inputs are not republished.

Each day's `main.rs` gets them via `aoc::inputs!()`.
