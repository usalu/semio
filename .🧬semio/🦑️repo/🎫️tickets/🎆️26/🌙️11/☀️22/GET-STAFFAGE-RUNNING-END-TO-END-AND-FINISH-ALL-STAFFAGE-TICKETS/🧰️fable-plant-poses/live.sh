#!/bin/sh
# 📡 Proofs on the live catalog after landing, one capacity grant per plant: the catalog file is the validated candidate byte for byte (cmp), the guard measure in every pose (measure.ts --poses) and the check CLI (--asset); one line per plant in live/summary.txt: live.sh <bun> <MB> <slug>...
bun="$1"; mb="$2"; shift 2
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/../🗑️generated/fable-plant-poses"; R="/Users/ueli/Documents/semio"; S="$R/🎓️teaching/🏛️architecture/🧍️staffage"; mkdir -p "$G/live"
if [ "${INSIDE:-}" != 1 ]; then for slug in "$@"; do INSIDE=1 repo capacity run --memory="$mb" --language=en -- "$0" "$bun" "$mb" "$slug" 2> "$G/live/$slug.gate"; done; exit 0; fi
slug="$1"
cmp -s "$S/🗂️catalog/🌳️vegetation/$slug/🔣️.json" "$D/landing/$slug.json"; same=$?
"$bun" "$D/measure.ts" --catalog "$S/🗂️catalog" --poses "$slug" > "$G/live/$slug.measure.txt" 2>&1; m=$?
"$bun" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$slug" > "$G/live/$slug.check.txt" 2>&1; c=$?
echo "$slug: catalog file is the candidate $same | measure $m ($(grep -c 'PASS$' "$G/live/$slug.measure.txt") PASS $(grep -c 'FAIL$' "$G/live/$slug.measure.txt") FAIL) | check $c ($(grep '✓\|✗' "$G/live/$slug.check.txt" | tail -1 | cut -c1-60))" >> "$G/live/summary.txt"
