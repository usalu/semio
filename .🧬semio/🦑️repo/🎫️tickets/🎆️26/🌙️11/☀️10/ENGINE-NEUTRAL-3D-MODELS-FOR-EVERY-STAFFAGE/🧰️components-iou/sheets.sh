#!/bin/bash
# 🗂️ One contact sheet per asset and language: rows are the scales, columns elevation, front, plan.
T="$(cd "$(dirname "$0")" && pwd)"; O="$T/../🗑️generated/components-iou/renders"
sheet() { slug="$1"; lang="$2"; shift 2; files=()
  for scale in "$@"; do for vp in elevation front plan; do files+=("$(find "$O/$slug-$scale-$vp-$lang" -name '*.png' | head -1)"); done; done
  repo tools exec bun -- "$T/sheet.ts" "$O/../sheet-$slug-$lang.png" 3 640 "${files[@]}"; }
for lang in en de; do sheet panel-radiator $lang 50 100 200; sheet sectional-garage-door $lang 50 100 200 500; sheet spiral-stair $lang 50 100 200 500; done
echo "sheets done"
