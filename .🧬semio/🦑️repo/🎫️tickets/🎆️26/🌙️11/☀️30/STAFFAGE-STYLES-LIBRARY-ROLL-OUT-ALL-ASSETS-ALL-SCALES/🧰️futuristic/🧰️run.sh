#!/bin/sh
# 🏃️ Runs one atelier script with the repo's bun under a capacity grant: sh ./🧰️run.sh <script.ts> [args…]
cd "$(dirname "$0")" || exit 1
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun 2>/dev/null | head -1)
[ -x "$BUN" ] || BUN=$(ls "$LOCALAPPDATA"/semio/runtimes/bun/*/bun.exe "$HOME"/.cache/semio/runtimes/bun/*/bun 2>/dev/null | head -1)
exec repo capacity run --memory=1500 --cpu=1 -- "$BUN" "$@" 2>&1 | grep -v "^\[capacity\]"
