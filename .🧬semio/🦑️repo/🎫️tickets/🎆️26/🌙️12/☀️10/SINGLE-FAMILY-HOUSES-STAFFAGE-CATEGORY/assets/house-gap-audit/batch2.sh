#!/bin/sh
# 🖼️ One capacity admission: measurements, lettering check and renders of the audit. Output under each asset folder's 🗑️generated (deleted afterwards) and 🗑️generated/house-gap-audit.
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
BUN=$(ls /Users/ueli/Documents/semio/.cache/b/t/m/bun/*/bun | head -1)
O="$K/🗑️generated/house-gap-audit"; mkdir -p "$O"
A="$K/assets"
cd "$A/courtyard-pool-house" || exit 1
for s in 50 100 200 500; do $BUN measure-courtyard-pool-house.ts 🔣️.json $s thermal-coverage soffit > "$O/measure-courtyard-soffit-$s.txt" 2>&1; $BUN measure-courtyard-pool-house.ts 🔣️.json $s all glaz > "$O/measure-courtyard-glaz-$s.txt" 2>&1; done
cd "$A/corner-football-house" || exit 1
$BUN letter-corner-football-house.ts 50,100 en,de all > "$O/letter-corner.txt" 2>&1
cd "$A/stacked-box-house" || exit 1
for l in en de; do for s in 100 500; do DRAW_LANGUAGE=$l $BUN draw-stacked-box-house.ts $s set section-a,ground-floor-plan,middle-floor-plan,top-floor-plan > "$O/draw-stacked-$l-$s.txt" 2>&1; done; done
cd "$A/slope-cantilever-house" || exit 1
for l in en de; do $BUN draw-slope-cantilever-house.ts 500 set west-elevation,east-elevation,section-a,site-plan light-line $l > "$O/draw-slope-$l-500.txt" 2>&1; done
cd "$A/hillside-badminton-house" || exit 1
for l in en de; do for s in 50 100 200 500; do
  if [ $s = 500 ]; then G="site-plan,cellar-plan,ground-floor-plan,upper-floor-plan top-floor-plan,section-a,south-elevation,north-elevation east-elevation,west-elevation"; else G="cellar-plan,ground-floor-plan,upper-floor-plan,top-floor-plan roof-plan,section-a,section-b,section-c south-elevation,north-elevation,east-elevation,west-elevation"; fi
  for g in $G; do HBH_LANG=$l $BUN render-hillside-badminton-house.ts $s $g light-line 2 >> "$O/render-hillside-$l.txt" 2>&1; done
done; done
echo finished > "$O/done2"
