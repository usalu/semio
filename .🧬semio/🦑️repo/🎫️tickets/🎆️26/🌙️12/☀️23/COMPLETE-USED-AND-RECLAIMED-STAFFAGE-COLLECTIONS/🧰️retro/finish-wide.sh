#!/bin/bash
# 🏁️ Final uncut sheets and checks of one retro rendition (for assets the styled preview cannot evaluate, and for review at double size): finish-wide.sh <slug> <pose> <clip> <t> [publish]. Writes the catalog file from the script, keeps the four scale sheets, one pose and one clip sheet at 1:50 and the proof of all scales (proof/<slug>.png) in 🗑️generated/retro/<slug>/.
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$(ls -d "$K"/../../../*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES)"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); slug=$1; G="$K/🗑️generated/retro/$slug"; cd "$R"
python3 "$K/🧰️retro/$slug.py" || exit 1
[ -n "$slug" ] && rm -rf "$K/🗑️generated/retro/$slug" "$K/🗑️generated/retro/try-$slug"; mkdir -p "$G/proof"
for s in 50 100 200 500; do "$K/🧰️retro/sheet-wide.sh" "$slug" "s$s" --scale "$s"; done
"$K/🧰️retro/sheet-wide.sh" "$slug" "s50-pose-$2" --scale 50 --pose "$2"
"$K/🧰️retro/sheet-wide.sh" "$slug" "s50-clip-$3" --scale 50 --clip "$3" --t "$4"
"$K/🧰️retro/sheet-wide.sh" "$slug" all >/dev/null; mv "$G/$slug-all.png" "$G/proof/$slug.png"
[ "$5" = publish ] && python3 "$K/slot.py" "$BUN" "$K/publish.ts" "$slug" 2>&1 | tail -2
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-styles-all.ts" --style retro --asset "$slug" 2>&1 | tail -3
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-volumes.ts" --style retro --asset "$slug" 2>&1 | tail -3
ls "$G" "$G/proof"
