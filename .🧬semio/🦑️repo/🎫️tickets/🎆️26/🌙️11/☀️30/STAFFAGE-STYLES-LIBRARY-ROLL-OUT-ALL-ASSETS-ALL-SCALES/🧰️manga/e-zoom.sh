#!/bin/sh
# 🔬️ Worker manga-e: crops a part of a look sheet and enlarges it three times: sh e-zoom.sh <png> <x0%> <x1%> <y0%> <y1%> <suffix>  (writes <png>-<suffix>.png)
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="$(sh "$HERE/c-crop.sh" "$@" | awk '{print $1}')"
W=$(sips -g pixelWidth "$OUT" | tail -1 | awk '{print $2}')
sips --resampleWidth $((W * 3)) "$OUT" >/dev/null 2>&1
echo "$OUT"
