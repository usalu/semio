#!/bin/sh
# 👀️ Renders the candidate in 3D for the eye: sh look-twin-cantilever-house.sh <scale> <paint role|material> <turn:tilt[:cut]>… ; prints the PNG paths.
A="$(cd "$(dirname "$0")" && pwd)"; K="$(dirname "$(dirname "$A")")"
T="$K/../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); S=$1; P=$2; shift 2
cd "$T" || exit 1
for v in "$@"; do
  turn=${v%%:*}; rest=${v#*:}; tilt=${rest%%:*}; cut=; case "$rest" in *:cut) cut=--cut;; esac
  sh "$K/perfection/run.sh" "$BUN" r3-sheet.ts --file "$A/🔣️.json" --scale "$S" --no-rig --no-labels --only three-quarter --turn "$turn" --tilt "$tilt" --paint "$P" $cut | tail -1
done
