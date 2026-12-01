#!/usr/bin/env bash
# Shared helpers for the AoC scripts.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export ROOT
YEAR="${AOC_YEAR:-2026}"
export YEAR

die() { printf 'error: %s\n' "$*" >&2; exit 1; }
info() { printf '\033[36m==>\033[0m %s\n' "$*" >&2; }

# normalise "1", "01", "day1", "day01" -> 1
day_num() {
  local raw="${1:-}"
  raw="${raw#day}"
  raw="${raw#0}"
  [[ "$raw" =~ ^[0-9]+$ ]] || die "day must be a number 1-25 (got '${1:-}')"
  (( raw >= 1 && raw <= 25 )) || die "day must be between 1 and 25 (got $raw)"
  printf '%d' "$raw"
}

day_pad() { printf '%02d' "$(day_num "$1")"; }
day_dir() { printf '%s/days/day%s' "$ROOT" "$(day_pad "$1")"; }
day_crate() { printf 'day%s' "$(day_pad "$1")"; }

# Load .env without executing it; only KEY=VALUE lines.
load_env() {
  local f="$ROOT/.env"
  [[ -f "$f" ]] || return 0
  local line key val
  while IFS= read -r line || [[ -n "$line" ]]; do
    line="${line%$'\r'}"
    [[ "$line" =~ ^[[:space:]]*# ]] && continue
    [[ "$line" =~ ^[[:space:]]*$ ]] && continue
    line="${line#export }"
    [[ "$line" == *=* ]] || continue
    key="${line%%=*}"; val="${line#*=}"
    key="${key//[[:space:]]/}"
    # strip one layer of matching quotes
    [[ "$val" == \"*\" ]] && val="${val:1:${#val}-2}"
    [[ "$val" == \'*\' ]] && val="${val:1:${#val}-2}"
    [[ -n "$key" ]] && export "$key=$val"
  done < "$f"
}

# Print the leading comment block of a script as its --help text.
usage_from_header() {
  awk 'NR==1 && /^#!/ {next} /^#/ {sub(/^# ?/,""); print; next} {exit}' "$1"
}

require_session() {
  load_env
  [[ -n "${AOC_SESSION:-}" ]] || die "AOC_SESSION is not set.
  1. Log in at https://adventofcode.com
  2. DevTools > Application > Cookies > copy the 'session' value
  3. echo 'AOC_SESSION=<value>' >> $ROOT/.env   (.env is gitignored)"
}
