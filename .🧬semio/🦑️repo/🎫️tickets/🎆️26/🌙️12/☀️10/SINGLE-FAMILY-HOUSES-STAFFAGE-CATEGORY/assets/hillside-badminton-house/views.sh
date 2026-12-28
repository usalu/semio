#!/bin/sh
# 🎥️ Renders painted 3D views of the candidate through the shared slots and joins them to one contact sheet: `sh views.sh <scale> <name> <turn>:<tilt>[:cut] ...`; prints the sheet path.
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
scale=$1; name=$2; shift 2; files=""
cd "$T" || exit 1
for view in "$@"; do
  turn=${view%%:*}; rest=${view#*:}; tilt=${rest%%:*}; cut=""
  case "$view" in *:cut) cut="--cut";; esac
  f=$(sh "$K/perfection/run.sh" "$BUN" r3-sheet.ts --file "$K/assets/hillside-badminton-house/🔣️.json" --scale "$scale" --paint material --no-rig --no-labels --only three-quarter --turn "$turn" --tilt "$tilt" $cut 2>&1 | grep '\.png' | tail -1)
  g="$K/perfection/🗑️generated/hillside-badminton-house/v-$turn-$tilt$cut.png"; mkdir -p "$(dirname "$g")"; cp "$f" "$g"; files="$files $g"
done
cd "$K/perfection" && sh run.sh "$BUN" contact.ts "🗑️generated/hillside-badminton-house/$name.png" 2 $files && echo "$K/perfection/🗑️generated/hillside-badminton-house/$name.png"
