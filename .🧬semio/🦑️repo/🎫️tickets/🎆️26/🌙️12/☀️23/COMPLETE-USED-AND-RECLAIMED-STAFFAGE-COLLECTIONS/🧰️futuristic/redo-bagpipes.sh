#!/bin/sh
# 🎒 Rewrites, publishes and checks the futuristic bagpipes, then paints the drawing at 1:50: redo-bagpipes.sh
K="$(cd "$(dirname "$0")/.." && pwd -P)"
sh "$K/🧰️futuristic/finish-brass.sh" used-bagpipes; R="$(cd "$K/../../../../../../.." && pwd)"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$R" && python3 "$K/slot.py" "$BUN" "$K/🧰️futuristic/look.ts" used-bagpipes --scales 50 --width 3000 2>&1 | tail -1
