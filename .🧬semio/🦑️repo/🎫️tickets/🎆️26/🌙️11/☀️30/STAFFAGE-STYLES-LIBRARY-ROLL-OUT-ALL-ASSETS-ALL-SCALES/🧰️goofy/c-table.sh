#!/bin/sh
# 📋 Measures goofy renditions for a chunk report: sh c-table.sh <slug>…; runs `b-look.ts look` for every scale of every asset and writes the validator, envelope and silhouette lines to ../🗑️generated/goofy/c-table.txt.
cd "$(dirname "$0")" || exit 1
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun 2>/dev/null | head -1)
out="$PWD/../🗑️generated/goofy/c-table.txt"
: > "$out"
for slug in "$@"; do
  for s in 50 100 200 500; do
    repo capacity run --memory=1500 --cpu=1 -- "$bun" ./b-look.ts look "$slug" --scale "$s" 2>&1 | grep -E "^==|validate|kernel|envelope rest|^  |3D vs 2D" >> "$out"
  done
done
echo "$out"
