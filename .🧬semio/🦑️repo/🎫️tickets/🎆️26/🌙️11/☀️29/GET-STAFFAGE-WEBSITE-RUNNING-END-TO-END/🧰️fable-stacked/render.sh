#!/bin/sh
# 🖼️ Renders the stacked-box-house drawings that HG-4 and HG-5 touch as grids of four, en and de, at 1:50, 1:100, 1:200 and 1:500: `render.sh` writes `stacked-box-house.s<scale>.<a|p>-<en|de>.png` (a: section A-A, section B-B, south and east elevation; p: ground, middle and top floor plan, roof plan or, at 1:500, the cellar plan) into the asset's `🗑️generated`.
A="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/assets/stacked-box-house"
for l in en de; do
  for s in 50 100 200 500; do
    DRAW_LANGUAGE=$l "$A/g.sh" $s a-$l section-a,section-b,elevation-south,elevation-east
    [ $s = 500 ] && last=cellar-plan || last=roof-plan
    DRAW_LANGUAGE=$l "$A/g.sh" $s p-$l ground-floor-plan,middle-floor-plan,top-floor-plan,$last
  done
done
echo finished
