#!/bin/sh
# 🖼️ Proof of one catalog asset, then dark-line SVG and PNG of the given rows "<scale> <pose> <viewpoint> <language>": render.sh <bun> <category>/<slug> <row>...
bun="$1"; ref="$2"; slug="${ref#*/}"; shift 2
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🗑️generated/fable-silhouette"
(cd "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE" && "$bun" r3-validate.ts "$ref" --catalog-only --volumes) > "$G/proof-$slug.log" 2>&1; echo "proof exit $?"
for row in "$@"; do set -- $row
  d="$G/render/$slug-$1-$2-$3-$4"
  "$bun" "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️cli/🟦️.ts" --asset "$slug" --style realistic --pose "$2" --view dark-line --viewpoint "$3" --scale "$1" --fps 25 --format svg --language "$4" --out "$d" > "$d.log" 2>&1 || echo "FAILED $row"
done
"$bun" "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/png.ts" 1800 $(find "$G/render" -name "*.svg" -path "*$slug-*") > "$G/png-$slug.log" 2>&1; echo "png exit $?"
