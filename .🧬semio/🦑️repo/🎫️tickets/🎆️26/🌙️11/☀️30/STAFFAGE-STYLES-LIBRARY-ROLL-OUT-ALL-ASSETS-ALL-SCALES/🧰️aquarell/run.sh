#!/bin/sh
# 🏃 Rebuilds one aquarell sheet, checks it and renders the 2D sheet and the 3D look of every new scale: sh run.sh <slug> [look3d arguments]
cd "$(dirname "$0")" || exit 1
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
slug=$1; shift
python3 "$slug.py" || exit 1
repo capacity run --memory=1500 --cpu=1 -- "$BUN" check.ts "$slug" 2>&1 | grep -v "^\[capacity" | awk '/1:50/{skip=1} /1:(100|200|500)/{skip=0} !skip' | sed -E 's/ real \[[^]]*\]//'
repo capacity run --memory=1500 --cpu=1 -- "$BUN" look.ts "$slug" --scales 100,200,500 2>&1 | grep -v "^\[capacity"
for scale in 100 200 500; do
  repo capacity run --memory=1500 --cpu=1 -- "$BUN" look3d.ts --asset "$slug" --scale "$scale" "$@" 2>&1 | grep -E "issue|ENVELOPE|silhouette|^  |rest:|rror" | sed -E "s/^/  $scale /; s/\(real [^)]*\)//g; s/ \| 3D vs realistic 2D.*//"
done
