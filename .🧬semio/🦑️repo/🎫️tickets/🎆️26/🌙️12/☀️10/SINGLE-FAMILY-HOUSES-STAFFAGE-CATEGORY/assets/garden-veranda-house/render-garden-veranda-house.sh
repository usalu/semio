#!/bin/sh
# 🎥️ Renders the candidate in material colours from the given turns and makes one contact sheet: sh render-garden-veranda-house.sh <name> <scale> <tilt> <extra flag or -> <turn>…
K="$(cd "$(dirname "$0")/../.." && pwd)"; P="$K/perfection"; G="$P/🗑️generated/garden-veranda-house"
T="$K/../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); C="$K/assets/garden-veranda-house/🔣️.json"
name=$1; scale=$2; tilt=$3; extra=$4; shift 4; mkdir -p "$G"; files=""
[ "$extra" = "-" ] && extra=""
cd "$T" || exit 1
for t in "$@"; do
  out=$(sh "$P/run.sh" "$BUN" r3-sheet.ts --file "$C" --scale "$scale" --no-rig --no-labels --only three-quarter --turn "$t" --tilt "$tilt" --paint material $extra 2>&1 | grep -o '/.*\.png' | tail -1)
  cp "$out" "$G/tq.$name.$t.png"; files="$files $G/tq.$name.$t.png"
done
cd "$P" && sh run.sh "$BUN" contact.ts "$G/sheet.$name.png" 2 $files
echo "$G/sheet.$name.png"
