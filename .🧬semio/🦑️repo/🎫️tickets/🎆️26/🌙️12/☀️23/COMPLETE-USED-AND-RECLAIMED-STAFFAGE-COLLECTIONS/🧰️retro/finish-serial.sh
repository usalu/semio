#!/bin/bash
# 🏁️ Final sheets and checks of one retro rendition, one render at a time (headless Chrome fails under parallel load): finish-serial.sh <slug> <pose> <clip> <t> [publish]. Writes the catalog file from the script and keeps the four scale contact sheets, one pose and one clip sheet at 1:50 and the 2D proof of all scales (proof/<slug>.png) in 🗑️generated/retro/<slug>/.
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$(ls -d "$K"/../../../*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES)"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); slug=$1; G="$K/🗑️generated/retro/$slug"; cd "$R"
[ -n "$slug" ] || exit 1
python3 "$K/🧰️retro/$slug.py" || exit 1
rm -rf "$G" "$K/🗑️generated/retro/try-$slug"; mkdir -p "$G"
run() { name=$1; shift; for try in 1 2 3; do python3 "$K/slot.py" "$BUN" "$T2/🧰️styled-model-preview.ts" --asset "$slug" --style retro --out "$G/all-$name" "$@" 2>&1 | grep -E '^==|validators|issue|volume-|style-|envelope rest|silhouette'; sheet="$(find "$G/all-$name" -name '*contact*.png' | head -1)"; [ -n "$sheet" ] && break; echo "retry $name"; done; if [ -n "$sheet" ]; then mv "$sheet" "$G/$slug-$name.png"; else echo "MISSING SHEET $name"; fi; rm -rf "$G/all-$name"; }
for s in 50 100 200 500; do run "s$s" --scale "$s"; done
run "s50-pose-$2" --scale 50 --pose "$2"; run "s50-clip-$3" --scale 50 --clip "$3" --t "$4"
[ "$5" = publish ] && python3 "$K/slot.py" "$BUN" "$K/publish.ts" "$slug" 2>&1 | tail -2
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-styles-all.ts" --style retro --asset "$slug" 2>&1 | tail -3
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-volumes.ts" --style retro --asset "$slug" 2>&1 | tail -3
python3 "$K/slot.py" "$BUN" "$T2/🧰️retro/proof.ts" --asset "$slug" --tag "k-$slug" 2>&1 | grep -E '^==|envelope|silhouette' | cut -c1-300
mkdir -p "$G/proof"; mv "$T2/🗑️generated/retro/k-$slug"/*.png "$G/proof/" 2>/dev/null; rm -rf "$T2/🗑️generated/retro/k-$slug"
ls "$G" "$G/proof"
