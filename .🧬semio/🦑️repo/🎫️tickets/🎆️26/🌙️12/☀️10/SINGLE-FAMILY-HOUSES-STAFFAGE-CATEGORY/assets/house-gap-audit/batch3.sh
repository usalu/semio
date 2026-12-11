#!/bin/sh
# 🖼️ Reading-size renders of the hillside-badminton drawings not yet read: one PNG per drawing, 1:50 plans cropped to the house. Output in the asset's 🗑️generated (deleted afterwards).
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
BUN=$(ls /Users/ueli/Documents/semio/.cache/b/t/m/bun/*/bun | head -1)
cd "$K/assets/hillside-badminton-house" || exit 1
for l in en de; do
  for id in cellar-plan ground-floor-plan upper-floor-plan top-floor-plan roof-plan; do HBH_LANG=$l HBH_CROP=0.22,0.12,0.56,0.7 $BUN render-hillside-badminton-house.ts 50 $id light-line 1; done
  for id in section-a section-b section-c south-elevation north-elevation east-elevation west-elevation; do HBH_LANG=$l $BUN render-hillside-badminton-house.ts 50 $id light-line 1; done
  for id in section-a section-b section-c south-elevation east-elevation; do HBH_LANG=$l $BUN render-hillside-badminton-house.ts 200 $id light-line 1; done
  for id in east-elevation west-elevation section-a; do HBH_LANG=$l $BUN render-hillside-badminton-house.ts 500 $id light-line 1; done
done
echo finished > "$K/assets/hillside-badminton-house/🗑️generated/done3"
