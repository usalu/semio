#!/bin/bash
# 🔍️ Overlays for several views in one capacity request: diag.sh <slug> "<scale> <pose> <view>"...
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/../🗑️generated/components-iou"; mkdir -p "$G"
slug="$1"; shift
for a in "$@"; do set -- $a
  repo tools exec bun -- "$T/diag.ts" "$slug" "$1" "$2" "$3" "$G/diag-$slug-$1-$2-$3.svg" 2>&1 | grep -E "iou|rror"
  repo tools exec bun -- "$T/png.ts" 1600 "$G/diag-$slug-$1-$2-$3.svg"
done
