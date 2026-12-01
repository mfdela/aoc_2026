#!/usr/bin/env bash
# Download the puzzle input for a day into days/dayNN/{p1.txt,p2.txt}
#
#   scripts/fetch_input.sh 3          # fetch day 3
#   scripts/fetch_input.sh 3 --force  # re-download, overwriting
#
# AoC serves ONE input per day, shared by both parts. We write it to p1.txt and
# mirror it to p2.txt so part 2 can be edited independently (e.g. trimmed down
# for debugging) without clobbering part 1.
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
p1="$dir/p1.txt"
p2="$dir/p2.txt"

if [[ -s "$p1" && $FORCE -eq 0 ]]; then
  info "day $n input already present ($(wc -c < "$p1") bytes) - use --force to re-download"
  [[ -s "$p2" ]] || cp "$p1" "$p2"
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

install -m 0644 "$tmp" "$p1"
cp "$p1" "$p2"
info "wrote $(wc -l < "$p1") lines / $(wc -c < "$p1") bytes -> ${p1#$ROOT/} and ${p2#$ROOT/}"
