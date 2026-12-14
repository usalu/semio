#!/bin/zsh
# 🖼️ Renders rows "<asset id> <scale> <pose> <viewpoint> <view>" of the staged catalog to SVG and PNG under one capacity grant: render.sh "<row>"… (output in 🗑️generated/fable-balance-c/render)
R=/Users/ueli/Documents/semio
L="${0:A:h}"
G="${L:h}/🗑️generated/fable-balance-c"
cd "$R" || exit 1
if [[ "$1" != --inside ]]; then
  repo capacity run --memory=1500 --language=en -- zsh "$L/render.sh" --inside "$@" 2>&1 | grep -v '^Run 2026\|^\[capacity\]\|^\[tools\]\|^Waiting\|^Queued'
  exit
fi
shift
mkdir -p "$G/render"
for row in "$@"; do
  p=(${=row})
  d="$G/render/${p[1]}-${p[2]}-${p[3]}-${p[4]}-${p[5]}"; rm -rf "$d"
  repo tools exec bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️cli/🟦️.ts" --catalog "$G/catalog" --asset "${p[1]}" --style realistic --pose "${p[3]}" --view "${p[5]}" --viewpoint "${p[4]}" --scale "${p[2]}" --fps 25 --format svg --language en --out "$d" > "$d.log" 2>&1 || echo "FAILED $row"
done
repo tools exec bun -- ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/png.ts" 1400 $(find "$G/render" -name "*.svg") > "$G/render/png.log" 2>&1; echo "png exit $?"
