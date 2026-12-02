#!/bin/sh
# 🔭️ Worker c: looks at one rendition at the given scales: sh look.sh <slug> "<scales>" [look flags…] (console trimmed; PNG per scale in ../🗑️generated/futuristic/).
cd "$(dirname "$0")" || exit 1
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
slug=$1; scales=$2; shift 2
for scale in $scales; do
  for try in 1 2 3; do
    repo capacity run --memory=1500 --cpu=1 -- "$BUN" ./🔭️look-c.ts --asset "$slug" --scale "$scale" "$@" > "/tmp/look-c-$$.log" 2>&1 && break
    grep -q "rasterising" "/tmp/look-c-$$.log" || break
  done
  printf '1:%s ' "$scale"; grep -v "^\[capacity\]\|^ *at \|^written\|^volume validators\|^  volume-\|^==" "/tmp/look-c-$$.log" | sed -E 's/\(real [^)]*\) //g; s/3D vs 2D rendition edge deviation/2D/; s/3D vs realistic 2D/real/; s/3D envelope //; s/^silhouette //' | cut -c1-170 | head -${LINES_MAX:-12} | tr '\n' ';'; echo
  rm -f "/tmp/look-c-$$.log"
done
