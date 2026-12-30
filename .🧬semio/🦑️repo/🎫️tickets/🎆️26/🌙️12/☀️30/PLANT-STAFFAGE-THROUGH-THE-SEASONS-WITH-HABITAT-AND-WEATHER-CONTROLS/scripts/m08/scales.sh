#!/bin/bash
# 🔭️ Quick looks of one plant at the three coarser scales, elevation over plan: scales.sh <asset> <stages csv> <name>
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"; G="$T/🗑️generated/m08"
S=/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation
for s in 100 200 500; do "$T/scripts/m08/look.sh" "$1" "$S/$1/🍂️season/🔣️.json" $s "$G/$3-$s.png" elevation,plan "$2" 0.5 0 0 0 $((40000 / s + 240)); done
