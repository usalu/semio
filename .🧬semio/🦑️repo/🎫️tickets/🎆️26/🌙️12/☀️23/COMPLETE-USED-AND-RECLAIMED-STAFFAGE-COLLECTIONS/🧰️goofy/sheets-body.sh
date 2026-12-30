#!/bin/sh
# 🌿️ As sheets-in.sh, for assets whose realistic drawing has `body` shapes (used-pergola, used-raised-garden-bed): the preview runs with the preload drop-body-shapes.ts: sheets-body.sh <folder> <slug> <pose> <clip> <seconds>
set -u
K="$(cd "$(dirname "$0")/.." && pwd)"
R="$(cd "$K/../../../../../../.." && pwd)"
T2="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
OUT="$K/🗑️generated/goofy"
folder="$1"; shift; slug="$1"
cd "$R" || exit 1
run() { python3 "$K/slot.py" "$BUN" "$@" 2>&1; }
echo "## check-styles"; run "$T2/🧰️check-styles-all.ts" --style goofy --asset "$slug" | tail -6
echo "## check-volumes"; run "$T2/🧰️check-volumes.ts" --style goofy --asset "$slug" | tail -6
preview() { run --preload "$K/🧰️goofy/drop-body-shapes.ts" "$T2/🧰️styled-model-preview.ts" --asset "$slug" --style goofy --out "$K/🗑️generated" "$@" | grep -E "^==|validators|envelope pose|silhouette"; }
preview --scale 50 --pose "$2"; mv "$OUT/$slug-s50-contact.png" "$OUT/$slug-s50-pose-$2.png"
preview --scale 50 --clip "$3" --t "$4"; mv "$OUT/$slug-s50-contact.png" "$OUT/$slug-s50-clip-$3-$4s.png"
for scale in 50 100 200 500; do preview --scale "$scale"; done
find "$OUT" -name "$slug-s*" ! -name "*-contact.png" ! -name "*-pose-*.png" ! -name "*-clip-*.png" -delete
run "$T2/🧰️goofy/look.ts" --asset "$folder/$slug" --scale 50,100,200,500 | grep -E "^==|ground"
for scale in 50 100 200 500; do mv "$T2/🗑️generated/goofy/$slug-$scale.png" "$OUT/$slug-drawing-$scale.png"; done
rm -f "$T2/🗑️generated/goofy/$slug-"*.png
ls "$OUT" | grep "^$slug"
