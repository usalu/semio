#!/bin/bash
# 🖼️ Renders the three components at every authored scale, viewpoint and language in their default pose and rasterises them.
# usage: repo capacity run --memory=1000 -- render-all.sh
T="$(cd "$(dirname "$0")" && pwd)"; O="$T/../🗑️generated/components-iou/renders"; mkdir -p "$O"
"$T/render.sh" "$O" panel-radiator rated 50 100 200
"$T/render.sh" "$O" sectional-garage-door closed 50 100 200 500
"$T/render.sh" "$O" spiral-stair self-weight 50 100 200 500
find "$O" -name "*.svg" -print0 | xargs -0 repo tools exec bun -- "$T/png.ts" 1100
echo "render done"
