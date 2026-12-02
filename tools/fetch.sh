#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "usage: $0 <day 1-25>" >&2
  exit 2
fi

day=$1
if [[ ! $day =~ ^([1-9]|1[0-9]|2[0-5])$ ]]; then
  echo "day must be between 1 and 25" >&2
  exit 2
fi

if [[ -f .env ]]; then
  set -a
  # shellcheck disable=SC1091
  source .env
  set +a
fi

: "${AOC_SESSION:?set AOC_SESSION in your environment or .env}"

file=$(printf 'inputs/day%02d.txt' "$day")
curl --fail --silent --show-error \
  --cookie "session=$AOC_SESSION" \
  "https://adventofcode.com/2026/day/$day/input" \
  --output "$file"

echo "wrote $file"
