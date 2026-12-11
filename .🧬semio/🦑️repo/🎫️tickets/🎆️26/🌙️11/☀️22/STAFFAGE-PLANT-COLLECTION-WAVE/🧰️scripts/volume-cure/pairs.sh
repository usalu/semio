#!/usr/bin/env bash
# Usage: pairs.sh <label> <plant:coarse>...   pair.ts for every named pair inside one capacity request; text in 🗑️generated/volume-cure/<label>.txt, PNGs in 🗑️generated/volume-cure/<label>/. With FILES=<folder> the candidates <folder>/<plant>.json are measured instead of the catalog files.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$(cd "$HERE/../.." && pwd)"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
label="$1"; shift; O="$K/🗑️generated/volume-cure"; mkdir -p "$O/$label"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-1800}" -- "$0" "$label" "$@"; fi
: > "$O/$label.txt"
for pair in "$@"; do
  plant="${pair%%:*}"; coarse="${pair##*:}"
  if [ -n "${FILES:-}" ]; then spec=(--file "$FILES/$plant.json"); else spec=("$plant"); fi
  timeout 1200 "$BUN" "$HERE/pair.ts" "${spec[@]}" "$coarse" "$O/$label" >> "$O/$label.txt" 2>> "$O/$label.err" || echo "$pair FAILED $?" >> "$O/$label.txt"
done
