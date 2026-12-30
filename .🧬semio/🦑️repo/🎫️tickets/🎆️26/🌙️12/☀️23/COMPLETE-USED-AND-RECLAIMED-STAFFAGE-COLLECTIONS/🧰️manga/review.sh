#!/bin/sh
# 🖼️ Renders the review sheets of one published manga rendition: review.sh <folder> <slug> <step> [pose] [clip] [t]; step = checks | poses | sheets | inked
set -e
K="$(cd "$(dirname "$0")/.." && pwd)"; T2="$K/../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); f="$1"; s="$2"; D="$K/🗑️generated/manga"; R="$D/review/$s"; mkdir -p "$R"
pv(){ python3 "$K/slot.py" "$BUN" "$T2/🧰️styled-model-preview.ts" --asset "$s" --style manga --out "$D" "$@" 2>&1 | grep -E 'validators|envelope rest|silhouette' ; }
case "$3" in
checks) python3 "$K/slot.py" "$BUN" "$T2/🧰️check-styles-all.ts" --style manga --asset "$s" 2>&1 | tail -2; python3 "$K/slot.py" "$BUN" "$T2/🧰️check-volumes.ts" --style manga --asset "$s" 2>&1 | tail -2;;
poses) pv --scale 50 --pose "$4"; mv "$D/manga/$s-s50-contact.png" "$R/$s-s50-pose-$4-contact.png"; pv --scale 50 --clip "$5" --t "$6"; mv "$D/manga/$s-s50-contact.png" "$R/$s-s50-clip-$5-t$6-contact.png";;
sheets) for n in $4; do echo "1:$n"; pv --scale "$n"; mv "$D/manga/$s-s$n-contact.png" "$R/$s-s$n-contact.png"; done;;
inked) python3 "$K/slot.py" "$BUN" "$T2/🧰️manga/look.ts" --asset "$f/$s" --scales 50,100,200,500 2>&1 | grep -v 'png$'; for n in 50 100 200 500; do mv "$T2/🗑️generated/manga/look/$s-$n.png" "$R/$s-$n-inked.png"; done;;
esac
