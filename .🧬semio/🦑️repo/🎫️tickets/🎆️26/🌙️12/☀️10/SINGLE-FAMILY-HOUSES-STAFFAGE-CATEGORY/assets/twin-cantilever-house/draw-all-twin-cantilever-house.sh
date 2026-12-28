#!/bin/sh
# 🖨️ Draws drawings of the candidate as PNG: sh draw-all-twin-cantilever-house.sh <scale> <ids|all> [view]; env CROP, DRAW_LANGUAGE pass through.
A="$(cd "$(dirname "$0")" && pwd)"; K="$(dirname "$(dirname "$A")")"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$K/perfection" && HOUSE=twin-cantilever-house sh run.sh "$BUN" draw.ts "$1" set "$2" $3
