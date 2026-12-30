#!/bin/sh
# 🖼️ Renders the draft of the glazing rack: preview.sh sheets "50 100" | pose <pose> <scale> | clip <clip> <t> <scale> | inked
K="$(cd "$(dirname "$0")/.." && pwd -P)"; cd "$K/../../../../../../.."; T2="$K/../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); D="$K/🗑️generated/manga"; s=reclaimed-glazing-rack
pv(){ python3 "$K/slot.py" "$BUN" "$T2/🧰️styled-model-preview.ts" --asset $s --style manga --out "$D" --rendition "$D/$s.json" "$@" 2>&1 | grep -vE 'png$|^$' | cut -c1-400; }
case "$1" in
sheets) for n in $2; do echo "1:$n"; pv --scale $n; done;;
pose) pv --scale $3 --pose "$2"; mv "$D/manga/$s-s$3-contact.png" "$D/manga/$s-s$3-$2.png";;
clip) pv --scale $4 --clip "$2" --t $3; mv "$D/manga/$s-s$4-contact.png" "$D/manga/$s-s$4-$2.png";;
inked) python3 "$K/slot.py" "$BUN" "$T2/🧰️manga/look.ts" --asset "🧱️components/$s" --scales 50,100,200,500 --rendition "$D/$s.json" 2>&1 | cut -c1-400;;
esac
