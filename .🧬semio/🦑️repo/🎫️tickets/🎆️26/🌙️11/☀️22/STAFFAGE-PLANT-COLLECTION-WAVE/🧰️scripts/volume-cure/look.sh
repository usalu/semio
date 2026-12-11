#!/usr/bin/env bash
# Usage: look.sh <label> <plant> <scale>...   draw.ts of the candidate 🗑️generated/volume-cure/cand/<plant>.json (or of the catalog file with CATALOG=1): one PNG per scale in 🗑️generated/volume-cure/look/<plant>.<label>.s<scale>.png; one capacity request
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$(cd "$HERE/../.." && pwd)"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
label="$1"; plant="$2"; shift 2
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-1500}" -- "$0" "$label" "$plant" "$@"; fi
G="$K/🗑️generated/volume-cure/look"; mkdir -p "$G"
if [ "${CATALOG:-}" = 1 ]; then spec=("$plant"); else spec=(--file "$K/🗑️generated/volume-cure/cand/$plant.json"); fi
for s in "$@"; do timeout 900 "$BUN" "$HERE/draw.ts" "${spec[@]}" "$s" "$G/$plant.$label.s$s.png"; done
