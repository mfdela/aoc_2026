#!/usr/bin/env bash
# Compile (and optionally run) a day.
#   scripts/build_day.sh 3            # cargo build --release -p day03
#   scripts/build_day.sh 3 --run      # build then run
#   scripts/build_day.sh 3 --debug    # debug profile
#   scripts/build_day.sh 3 --check    # cargo check + clippy if available
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

MODE=build
PROFILE=release
ARGS=()
for a in "$@"; do
  case "$a" in
    --run|-r) MODE=run ;;
    --check|-c) MODE=check ;;
    --test|-t) MODE="test" ;;
    --debug|-d) PROFILE=debug ;;
    --release) PROFILE=release ;;
    -h|--help) usage_from_header "$0"; exit 0 ;;
    *) ARGS+=("$a") ;;
  esac
done
[[ ${#ARGS[@]} -ge 1 ]] || die "usage: $(basename "$0") <day> [--run|--check|--test] [--debug]"

n="$(day_num "${ARGS[0]}")"
dir="$(day_dir "$n")"
crate="$(day_crate "$n")"
[[ -f "$dir/Cargo.toml" ]] || die "$crate does not exist - run: ./aoc new $n"

flags=()
[[ "$PROFILE" == release ]] && flags+=(--release)

cd "$ROOT"
case "$MODE" in
  check)
    info "cargo fmt --check"
    cargo fmt -p "$crate" -- --check
    info "cargo check -p $crate"
    cargo check -p "$crate" "${flags[@]}"
    info "cargo clippy -p $crate"
    cargo clippy -p "$crate" --all-targets "${flags[@]}" -- -D warnings
    ;;
  test)
    info "cargo test -p $crate"
    cargo test -p "$crate" "${flags[@]}"
    ;;
  build)
    info "cargo build -p $crate ($PROFILE)"
    cargo build -p "$crate" "${flags[@]}"
    info "binary: target/$PROFILE/$crate"
    ;;
  run)
    if [[ ! -s "$dir/input.txt" ]]; then
      info "no input yet, fetching day $n"
      "$ROOT/scripts/fetch_input.sh" "$n"
    fi
    info "cargo run -p $crate ($PROFILE)"
    exec cargo run -q -p "$crate" "${flags[@]}"
    ;;
esac
