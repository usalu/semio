#!/bin/sh
# 🖼️ SVG and PNG of the given rows "<slug> <scale> <pose> <viewpoint> <view>" (view: dark-line, solid, ...) read from a catalog root (MODULES=<staffage folder> reads the product from a copy when the live one is mid-edit): render.sh <bun> <catalog root> <row>...
bun="$1"; root="$2"; shift 2
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/../🗑️generated/fable-trees/render"; R="/Users/ueli/Documents/semio"; M="${MODULES:-$R/🎓️teaching/🏛️architecture/🧍️staffage}"; mkdir -p "$G"
for row in "$@"; do set -- $row
  d="$G/$1-$2-$3-$4-$5"; rm -rf "$d"
  "$bun" "$M/🔨️modules/📤️export/🎬️cli/🟦️.ts" --catalog "$root" --asset "$1" --style realistic --pose "$3" --view "$5" --viewpoint "$4" --scale "$2" --fps 25 --format svg --language en --out "$d" > "$d.log" 2>&1 || echo "FAILED $row"
done
"$bun" "$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/png.ts" 1400 $(find "$G" -name "*.svg") > "$G/png.log" 2>&1; echo "png exit $?"
