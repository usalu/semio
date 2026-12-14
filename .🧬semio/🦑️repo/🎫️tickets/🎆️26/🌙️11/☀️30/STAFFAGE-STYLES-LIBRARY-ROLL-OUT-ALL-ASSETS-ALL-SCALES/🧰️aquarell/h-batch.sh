#!/bin/sh
# 🏘️ One heavy job for several house sheets in a row: real frames where only a draft exists, the sheet rebuilt on them, then check and looks (h-job.sh). Run under one grant: repo capacity run --memory=1500 --cpu=1 -- sh h-batch.sh <slug> …
cd "$(dirname "$0")" || exit 1
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
for slug in "$@"; do
  if grep -q '"draft": true' "../🗑️generated/aquarell/frames/$slug.json" 2>/dev/null || [ ! -f "../🗑️generated/aquarell/frames/$slug.json" ]; then
    rm -f "../🗑️generated/aquarell/frames/$slug.json"
    T=$(mktemp); /usr/bin/time -l -o "$T" "$BUN" frames.ts "🏠️houses/$slug" 2>&1 | tail -2
    awk '/maximum resident set size/ { printf "   frames peak %d MB\n", $1 / 1048576 }' "$T"; rm -f "$T"
  fi
  python3 "$slug.py" 2>&1 | tail -8
  sh h-job.sh "$slug"
done
