#!/bin/sh
# 🩺 One capacity admission for the whole audit: residuals of five houses, then the check CLI per house. Output under 🗑️generated/house-gap-audit.
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
S="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage"
BUN=$(ls /Users/ueli/Documents/semio/.cache/b/t/m/bun/*/bun | head -1)
O="$K/🗑️generated/house-gap-audit"; mkdir -p "$O"; cd "$S" || exit 1
$BUN "$K/assets/house-gap-audit/residuals.ts" corner-football-house courtyard-pool-house stacked-box-house slope-cantilever-house hillside-badminton-house > "$O/residuals.txt" 2>&1
for h in courtyard-pool-house stacked-box-house slope-cantilever-house hillside-badminton-house; do
  $BUN 🔨️modules/🗂️catalog/🩺️check/🟦️.ts --file "🗂️catalog/🏠️houses/$h/🔣️.json" > "$O/check-$h.txt" 2>&1
done
echo finished > "$O/done"
