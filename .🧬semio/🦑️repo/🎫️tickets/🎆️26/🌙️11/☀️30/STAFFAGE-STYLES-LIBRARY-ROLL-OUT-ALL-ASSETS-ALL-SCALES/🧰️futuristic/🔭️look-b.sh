#!/bin/sh
# 🔭️ Previews the futuristic 3D body of one asset at one scale with the roll-out preview tool (axonometrics, silhouettes over the 2D drawing, validators, envelope): sh 🔭️look-b.sh <slug> <scale> [--pose id | --clip id --t s] [--px-per-mm n]
# Output: 🗑️generated/futuristic/b/futuristic/<slug>-s<scale>-contact.png
HERE=$(cd "$(dirname "$0")" && pwd); T2=$(dirname "$HERE")
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
slug=$1; scale=$2; shift 2
out="$T2/🗑️generated/futuristic/b"; mkdir -p "$out"
for try in 1 2 3; do
  repo capacity run --memory=1500 --cpu=1 -- "$BUN" "$T2/🧰️styled-model-preview.ts" --asset "$slug" --style futuristic --scale "$scale" --out "$out" "$@" > "$out/$slug-$scale.log" 2>&1 && break
  grep -q "rasterising" "$out/$slug-$scale.log" || break
  sleep 2
done
grep -v "^ *at \|^\[capacity\]" "$out/$slug-$scale.log" | cut -c1-330
