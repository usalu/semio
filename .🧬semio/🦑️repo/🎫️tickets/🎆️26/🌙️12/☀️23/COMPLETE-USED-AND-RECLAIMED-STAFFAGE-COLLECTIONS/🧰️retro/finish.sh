#!/bin/bash
# 🏁️ Final sheets and checks of one retro rendition in the catalog: finish.sh <slug> <pose> <clip> <t> [publish]. Keeps only the six contact sheets in 🗑️generated/retro/<slug>/.
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$(ls -d "$K"/../../../*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES)"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); slug=$1; G="$K/🗑️generated/retro/$slug"; cd "$R"
rm -rf "$G"; mkdir -p "$G"
run() { name=$1; shift; python3 "$K/slot.py" "$BUN" "$T2/🧰️styled-model-preview.ts" --asset "$slug" --style retro --out "$G/all-$name" "$@" 2>&1 | grep -E '^==|validators|issue|volume-|style-|envelope rest|silhouette'; sheet="$(find "$G/all-$name" -name '*contact*.png' | head -1)"; if [ -n "$sheet" ]; then mv "$sheet" "$G/$slug-$name.png"; else echo "MISSING SHEET $name: render it again"; fi; rm -rf "$G/all-$name"; }
run s50 --scale 50 & run s100 --scale 100 & run s200 --scale 200 & wait
run s500 --scale 500 & run "s50-pose-$2" --scale 50 --pose "$2" & run "s50-clip-$3" --scale 50 --clip "$3" --t "$4" & wait
rm -rf "$K/🗑️generated/retro/try-$slug"
[ "$5" = publish ] && python3 "$K/slot.py" "$BUN" "$K/publish.ts" "$slug" 2>&1 | tail -2
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-styles-all.ts" --style retro --asset "$slug" 2>&1 | tail -3
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-volumes.ts" --style retro --asset "$slug" 2>&1 | tail -3
ls "$G"
