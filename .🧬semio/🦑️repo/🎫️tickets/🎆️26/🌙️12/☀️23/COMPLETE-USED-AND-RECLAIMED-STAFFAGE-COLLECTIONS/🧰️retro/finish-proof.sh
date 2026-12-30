#!/bin/bash
# 🏁️ Final sheets and checks of one retro rendition whose realistic drawing uses `body` shapes (the styled preview cannot evaluate those): finish-proof.sh <slug> <pose> <clip> <t> [publish]. Keeps the six proof sheets and the 2D proof of all scales in 🗑️generated/retro/<slug>/.
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$(ls -d "$K"/../../../*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES)"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); slug=$1; G="$K/🗑️generated/retro/$slug"; cd "$R"
python3 "$K/🧰️retro/$slug.py" || exit 1
rm -rf "$G"; mkdir -p "$G/proof"
run() { name=$1; shift; python3 "$K/slot.py" "$BUN" "$T2/🧰️retro/proof.ts" --asset "$slug" --tag "k-$slug-$name" "$@" 2>&1 | grep -E '^==|envelope|silhouette|issue|volume-|style-'; sheet="$(find "$T2/🗑️generated/retro/k-$slug-$name" -name '*.png' | head -1)"; if [ -n "$sheet" ]; then mv "$sheet" "$G/$slug-$name.png"; else echo "MISSING SHEET $name"; fi; rm -rf "$T2/🗑️generated/retro/k-$slug-$name"; }
for s in 50 100 200 500; do run "s$s" --scale "$s"; done
run "s50-pose-$2" --scale 50 --pose "$2"; run "s50-clip-$3" --scale 50 --clip "$3" --t "$4"
run all; mv "$G/$slug-all.png" "$G/proof/$slug.png"
[ "$5" = publish ] && python3 "$K/slot.py" "$BUN" "$K/publish.ts" "$slug" 2>&1 | tail -2
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-styles-all.ts" --style retro --asset "$slug" 2>&1 | tail -3
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-volumes.ts" --style retro --asset "$slug" 2>&1 | tail -3
ls "$G" "$G/proof"
