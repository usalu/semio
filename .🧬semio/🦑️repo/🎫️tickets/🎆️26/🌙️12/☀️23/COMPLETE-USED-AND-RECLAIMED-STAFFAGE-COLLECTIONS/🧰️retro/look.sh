#!/bin/bash
# 🔎️ Dry-runs one retro script and previews it: look.sh <slug> "<scales>" [extra preview flags]. Writes to 🗑️generated/retro/try-<slug> and 🗑️generated/retro/<slug>.
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$(ls -d "$K"/../../../*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES)"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); slug=$1; scales=$2; shift 2
G="$K/🗑️generated/retro"; cd "$R"
STAFFAGE_STYLE_OUT="$G/try-$slug" python3 "$K/🧰️retro/$slug.py" || exit 1
file=$(ls "$G"/try-$slug/*/"$slug"/*/retro/*.json)
for s in $scales; do python3 "$K/slot.py" "$BUN" "$T2/🧰️styled-model-preview.ts" --asset "$slug" --style retro --scale "$s" --out "$G/$slug" --rendition "$file" "$@" 2>&1 | grep -v '^$'; done
