#!/bin/bash
# 🖼️ Renders the two changed garage-door plans again (en and de) into renders-after and rasterises them.
T="$(cd "$(dirname "$0")" && pwd)"; O="$T/../🗑️generated/components-iou/renders-after"; mkdir -p "$O"
R="$(cd "$T/../../../../../../../.." && pwd)"; CLI="$R/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️cli/🟦️.ts"
for scale in 100 200; do for lang in en de; do
  repo tools exec bun -- "$CLI" --asset sectional-garage-door --style realistic --pose closed --view dark-line --viewpoint plan --scale "$scale" --fps 25 --format svg --language "$lang" --out "$O/$scale-$lang" || echo FAILED
done; done
find "$O" -name "*.svg" -print0 | xargs -0 repo tools exec bun -- "$T/png.ts" 1400
echo "render done"
