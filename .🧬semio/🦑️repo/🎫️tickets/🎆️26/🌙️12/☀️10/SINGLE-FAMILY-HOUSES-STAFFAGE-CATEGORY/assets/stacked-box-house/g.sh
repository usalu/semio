#!/bin/sh
# Renders a grid of up to four drawings of one scale with draw-stacked-box-house.ts and names it: g.sh <scale> <name> <id,id,…>
cd "$(dirname "$0")" && BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
$BUN draw-stacked-box-house.ts "$1" grid "$3" >/dev/null 2>&1 && mv "🗑️generated/stacked-box-house.s$1.set-1.png" "🗑️generated/stacked-box-house.s$1.$2.png" && echo "s$1.$2 ok"
