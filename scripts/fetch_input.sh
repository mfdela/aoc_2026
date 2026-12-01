#!/usr/bin/env bash
# Download the puzzle input for a day into days/dayNN/input.txt
#
#   scripts/fetch_input.sh 3          # fetch day 3
#   scripts/fetch_input.sh 3 --force  # re-download, overwriting
#
# AoC serves ONE input per day, shared by both parts: solving part 1 unlocks the
# part 2 text, not a new input. So there is a single input.txt per day.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

FORCE=0
ARGS=()
for a in "$@"; do
  case "$a" in
    -f|--force) FORCE=1 ;;
    -h|--help) usage_from_header "$0"; exit 0 ;;
    *) ARGS+=("$a") ;;
  esac
done
[[ ${#ARGS[@]} -ge 1 ]] || die "usage: $(basename "$0") <day> [--force]"

n="$(day_num "${ARGS[0]}")"
dir="$(day_dir "$n")"
input="$dir/input.txt"

if [[ -s "$input" && $FORCE -eq 0 ]]; then
  info "day $n input already present ($(wc -c < "$input") bytes) - use --force to re-download"
  exit 0
fi

require_session
command -v curl >/dev/null || die "curl is required"
mkdir -p "$dir"

url="${AOC_BASE_URL:-https://adventofcode.com}/$YEAR/day/$n/input"
tmp="$(mktemp "${TMPDIR:-/tmp}/aoc-input.XXXXXX")"
trap 'rm -f "$tmp"' EXIT

info "GET $url"
code="$(curl -sS -o "$tmp" -w '%{http_code}' \
  --compressed --retry 2 --retry-delay 2 --max-time 30 \
  -H "Cookie: session=${AOC_SESSION}" \
  -H "User-Agent: github.com/mfdela/aoc_2026 by mfdela (fetch_input.sh)" \
  "$url")" || die "curl failed"

case "$code" in
  200) : ;;
  400|401|403) die "HTTP $code - session cookie is missing/expired. Refresh AOC_SESSION in .env" ;;
  404) die "HTTP $code - day $n of $YEAR is not unlocked yet (unlocks 05:00 UTC on Dec $n)" ;;
  500) die "HTTP $code - AoC rejects the session cookie (malformed or not a real session).
Copy the full 'session' cookie value from a logged-in browser into .env" ;;
  429|503) die "HTTP $code - rate limited by adventofcode.com. Wait a few minutes and retry" ;;
  *)   die "HTTP $code - unexpected response:
$(head -c 300 "$tmp")" ;;
esac

if grep -qi "please don't repeatedly request\|Puzzle inputs differ by user" "$tmp"; then
  die "AoC returned a rate-limit/placeholder page instead of input:
$(head -c 300 "$tmp")"
fi
[[ -s "$tmp" ]] || die "downloaded input is empty"

install -m 0644 "$tmp" "$input"
info "wrote $(wc -l < "$input") lines / $(wc -c < "$input") bytes -> ${input#$ROOT/}"
