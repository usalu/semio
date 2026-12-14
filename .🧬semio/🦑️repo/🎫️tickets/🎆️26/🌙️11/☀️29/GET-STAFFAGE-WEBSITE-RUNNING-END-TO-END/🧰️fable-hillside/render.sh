#!/bin/sh
# 🖼️ Renders the hillside-badminton-house drawings that the HG-6, HG-7 and ruling 13 changes touch, en and de: `render.sh sheets` writes contact sheets of every drawing at every scale, `render.sh singles` one PNG per side elevation and section A-A at every scale and per renamed floor plan (cropped to the house) at 1:50, 1:100 and 1:200. Output: the asset's `🗑️generated/2d` (en) and `2d-de` (de), deleted after reading.
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$K/assets/hillside-badminton-house" || exit 1
for l in en de; do
  for s in 50 100 200 500; do
    if [ "$1" = sheets ]; then HBH_LANG=$l "$BUN" render-hillside-badminton-house.ts $s all light-line
    else
      HBH_LANG=$l "$BUN" render-hillside-badminton-house.ts $s east-elevation,west-elevation,section-a light-line 1
      [ $s = 500 ] || HBH_LANG=$l HBH_CROP=0.22,0.12,0.56,0.7 "$BUN" render-hillside-badminton-house.ts $s ground-floor-plan,top-floor-plan light-line 1
    fi
  done
done
echo finished
