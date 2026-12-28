#!/bin/sh
# 🗿️ Renders shaded 3D views of the candidate into the PNG folder of the house: sh v3.sh <scale> <turn>:<tilt>[:cut] …
A="$(cd "$(dirname "$0")" && pwd)"; K="$(dirname "$(dirname "$A")")"; P="$K/perfection"; G="$P/🗑️generated/stacked-box-house"
T="$(cd "$K/../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE" && pwd)"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); S=$1; shift; mkdir -p "$G"; cd "$T" || exit 1
for V in "$@"; do
  U=${V%%:*}; R=${V#*:}; I=${R%%:*}; C=; case "$V" in *:cut) C=--cut;; esac
  O=$(sh "$P/run.sh" "$BUN" r3-sheet.ts --file "$A/🔣️.json" --scale "$S" --no-rig --no-labels --only three-quarter --turn "$U" --tilt "$I" --paint material $C 2>&1 | grep -o '/.*\.png' | tail -1)
  [ -n "$O" ] && mv "$O" "$G/3d-s$S-$U-$I$C.png" && echo "$G/3d-s$S-$U-$I$C.png"
done
