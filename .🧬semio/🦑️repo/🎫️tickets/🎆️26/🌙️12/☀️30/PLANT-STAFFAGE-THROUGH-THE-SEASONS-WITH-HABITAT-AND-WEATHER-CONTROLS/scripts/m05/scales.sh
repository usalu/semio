#!/bin/bash
# 🔭️ scales.sh <asset> <season.json> <name> <stage:progress,…>: one sheet per coarse scale (1:100, 1:200, 1:500), elevation and plan, joined side by side into 🗑️generated/m05/<name>-<scale>.png.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
for s in 100 200 500; do SIZE=1500 "$T/scripts/m05/look.sh" "$1" "$2" $s "$4" elevation,plan "$3-$s"; done
