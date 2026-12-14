#!/bin/sh
# 🔁 Boxes, check CLI, whole-asset validation and guard measure in every pose of the two trees read from a catalog root, under one capacity grant: verify.sh <bun> <tag> <catalog root> [slug...]
bun="$1"; tag="$2"; root="$3"; shift 3; [ $# -eq 0 ] && set -- fig-tree honey-locust
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/../🗑️generated/fable-trees"; R="/Users/ueli/Documents/semio"
"$bun" "$D/extents.ts" "$G/extents-$tag.jsonl" default "$root" "$@" > "$G/extents-$tag.log" 2>&1; echo "extents exit $?"
for slug in "$@"; do
  "$bun" "$R/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --catalog "$root" --asset "$slug" > "$G/check-$slug-$tag.log" 2>&1; echo "check $slug exit $?"
  (cd "$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE" && "$bun" r3-validate.ts --file "$root/🌳️vegetation/$slug/🔣️.json" --volumes) > "$G/proof-$slug-$tag.log" 2>&1; echo "proof $slug exit $?"
  "$bun" "$D/measure.ts" --catalog "$root" --poses "$slug" > "$G/measure-$slug-$tag.log" 2>&1; echo "measure $slug exit $?"
done
