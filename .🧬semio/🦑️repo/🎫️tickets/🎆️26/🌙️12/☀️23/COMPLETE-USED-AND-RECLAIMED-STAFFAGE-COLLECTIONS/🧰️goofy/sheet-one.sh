#!/bin/sh
# 🖼️ Rebuilds the contact sheet and the drawing sheet of the given scales of one goofy rendition in 🗑️generated/goofy: sheet-one.sh <folder> <slug> <scale> [<scale> …]
set -u
K="$(cd "$(dirname "$0")/.." && pwd)"
R="$(cd "$K/../../../../../../.." && pwd)"
T2="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
OUT="$K/🗑️generated/goofy"
folder="$1"; slug="$2"; shift 2
cd "$R" || exit 1
run() { python3 "$K/slot.py" "$BUN" "$@" 2>&1; }
for scale in "$@"; do
  run "$T2/🧰️styled-model-preview.ts" --asset "$slug" --style goofy --out "$K/🗑️generated" --scale "$scale" | grep -E "^==|validators|envelope pose|silhouette"
  run "$T2/🧰️goofy/look.ts" --asset "$folder/$slug" --scale "$scale" | grep -E "^==|ground"
  mv "$T2/🗑️generated/goofy/$slug-$scale.png" "$OUT/$slug-drawing-$scale.png"
done
find "$OUT" -name "$slug-s*" ! -name "*-contact.png" ! -name "*-pose-*.png" ! -name "*-clip-*.png" -delete
