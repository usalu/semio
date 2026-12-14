#!/usr/bin/env bash
# Usage: proof.sh <plant>...   the product check CLI (every pose, 9 instants per clip, every scale, seven views, three viewpoints) and guard.ts (silhouette guard in every pose, three-views guard) of the candidate 🗑️generated/volume-cure/cand/<plant>.json, or of the catalog file with CATALOG=1; one capacity request (MEMORY in MB, default 1800); output 🗑️generated/volume-cure/proof/<plant>.{check,guard}.txt, one line per plant in 🗑️generated/volume-cure/proof/summary.txt
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$(cd "$HERE/../.." && pwd)"; ROOT="$(cd "$K/../../../../../../.." && pwd)"
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage"; BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-1800}" -- "$0" "$@"; fi
O="$K/🗑️generated/volume-cure/proof"; mkdir -p "$O"
for plant in "$@"; do
  if [ "${CATALOG:-}" = 1 ]; then file="$S/🗂️catalog/🌳️vegetation/$plant/🔣️.json"; else file="$K/🗑️generated/volume-cure/cand/$plant.json"; fi
  started=$(date +%s)
  (cd "$S" && timeout 3000 "$BUN" 🔨️modules/🗂️catalog/🩺️check/🟦️.ts --file "$file") > "$O/$plant.check.txt" 2>&1; c=$?
  timeout 3000 "$BUN" "$HERE/guard.ts" "$file" > "$O/$plant.guard.txt" 2>&1; g=$?
  echo "$plant check exit $c guard exit $g seconds $(( $(date +%s) - started )): $(grep -c '✓' "$O/$plant.check.txt") ✓ $(grep -c '✗' "$O/$plant.check.txt") ✗ | $(tail -1 "$O/$plant.guard.txt")" | tee -a "$O/summary.txt"
done
