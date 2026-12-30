#!/bin/sh
# 🔁 Renders one goofy contact sheet into 🗑️generated/goofy/<slug>-<name>.png and repeats up to five times when the headless rasteriser fails: contact-retry.sh <slug> <name> <preview arguments, e.g. --scale 50 --pose ID>
set -u
K="$(cd "$(dirname "$0")/.." && pwd)"
R="$(cd "$K/../../../../../../.." && pwd)"
T2="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
OUT="$K/🗑️generated/goofy"
slug="$1"; name="$2"; shift 2
scale=$(echo "$*" | sed -n 's/.*--scale \([0-9]*\).*/\1/p')
cd "$R" || exit 1
for attempt in 1 2 3 4 5; do
  rm -f "$OUT/$slug-s$scale-contact.png"
  python3 "$K/slot.py" "$BUN" "$T2/🧰️styled-model-preview.ts" --asset "$slug" --style goofy --out "$K/🗑️generated" "$@" 2>&1 | grep -E "^==|validators|envelope pose|silhouette"
  [ -f "$OUT/$slug-s$scale-contact.png" ] && break
  sleep 3
done
[ "$name" = "s$scale-contact" ] || mv "$OUT/$slug-s$scale-contact.png" "$OUT/$slug-$name.png"
find "$OUT" -name "$slug-s*" ! -name "*-contact.png" ! -name "*-pose-*.png" ! -name "*-clip-*.png" -delete
ls -la "$OUT/$slug-$name.png" | cut -c1-60
