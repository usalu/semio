#!/usr/bin/env bash
# Usage: crowns.sh <plant>...   typify.ts for the named plants with their arguments from crowns.txt (candidates in 🗑️generated/volume-cure/cand/<plant>.json, report lines in 🗑️generated/volume-cure/crowns.txt), then pair.ts of every typified scale (🗑️generated/volume-cure/crowns-pairs.txt); one capacity request
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$(cd "$HERE/../.." && pwd)"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-1800}" -- "$0" "$@"; fi
O="$K/🗑️generated/volume-cure"; mkdir -p "$O/cand" "$O/crowns-png"
for plant in "$@"; do
  line="$(grep "^$plant " "$HERE/crowns.txt")"; read -r -a words <<< "${line//TRY/$O/try}"
  timeout 2400 "$BUN" "$HERE/typify.ts" "${words[@]}" --out "$O/cand/$plant.json" >> "$O/crowns.txt" 2>> "$O/crowns.err" || { echo "$plant typify FAILED" >> "$O/crowns.txt"; continue; }
  scales="${words[2]}"
  for d in ${scales//,/ }; do timeout 1200 "$BUN" "$HERE/pair.ts" --file "$O/cand/$plant.json" "$d" "$O/crowns-png" >> "$O/crowns-pairs.txt" 2>> "$O/crowns.err" || echo "$plant:$d pair FAILED" >> "$O/crowns-pairs.txt"; done
done
