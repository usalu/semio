#!/usr/bin/env bash
# Usage: component.sh <label> <asset document json>...   measures candidate files in every pose (measure.ts), runs the check CLI with the volume rules on each (--file --volumes) and the silhouette and three-views guard; one capacity request (MEMORY in MB, default 1500; MEASURE_ONLY=1 stops after the measure); output 🗑️generated/fable-plants-components/components/<label>-<id>.{measure,check,guard}.txt
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; T="$(cd "$HERE/.." && pwd)"; ROOT="$(cd "$T/../../../../../../.." && pwd)"
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage"; BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"; PW="$T/../STAFFAGE-PLANT-COLLECTION-WAVE/🧰️scripts/volume-cure"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-1500}" --language=en -- "$0" "$@"; fi
G="$T/🗑️generated/fable-plants-components/components"; mkdir -p "$G"; label="$1"; shift
for file in "$@"; do file="$(cd "$(dirname "$file")" && pwd)/$(basename "$file")"; id="$(basename "$(dirname "$file")")"
  "$BUN" "$HERE/measure.ts" "$file" > "$G/$label-$id.measure.txt" 2>&1; m=$?
  if [ "${MEASURE_ONLY:-}" = 1 ]; then echo "$id measure $m ($(grep -c 'PASS$' "$G/$label-$id.measure.txt") PASS $(grep -c 'FAIL$' "$G/$label-$id.measure.txt") FAIL)"; grep 'FAIL$' "$G/$label-$id.measure.txt"; continue; fi
  (cd "$S" && "$BUN" 🔨️modules/🗂️catalog/🩺️check/🟦️.ts --file "$file" --volumes) > "$G/$label-$id.check.txt" 2>&1; c=$?
  "$BUN" "$PW/guard.ts" "$file" > "$G/$label-$id.guard.txt" 2>&1; g=$?
  echo "$id measure $m ($(grep -c 'PASS$' "$G/$label-$id.measure.txt") PASS $(grep -c 'FAIL$' "$G/$label-$id.measure.txt") FAIL) check $c ($(grep -c '✓' "$G/$label-$id.check.txt") ✓ $(grep -c '✗' "$G/$label-$id.check.txt") ✗) guard $g: $(tail -1 "$G/$label-$id.guard.txt")"; grep 'FAIL$' "$G/$label-$id.measure.txt"
done
