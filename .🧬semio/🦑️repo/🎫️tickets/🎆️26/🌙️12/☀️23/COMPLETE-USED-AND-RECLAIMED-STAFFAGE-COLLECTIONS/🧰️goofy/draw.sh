#!/bin/sh
# 🖍️ Leaves only the coloured drawing sheets of the four scales in 🗑️generated/goofy, assets and scales in parallel within the slot limiter: draw.sh <folder>/<slug>...
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); OUT="$K/🗑️generated/goofy"; mkdir -p "$OUT"; cd "$R" || exit 1
for a in "$@"; do for n in 50 100 200 500; do
  ( s="${a##*/}"; log=$(python3 "$K/slot.py" "$BUN" "$T2/🧰️goofy/look.ts" --asset "$a" --scale "$n" 2>&1)
    mv "$T2/🗑️generated/goofy/$s-$n.png" "$OUT/$s-drawing-$n.png" 2>/dev/null && echo "ok $s 1:$n" || printf 'FAILED %s 1:%s\n%s\n' "$s" "$n" "$log" ) &
done; done
wait
