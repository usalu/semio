#!/bin/bash
# 🎨️ shade.sh <asset> <season.json> <scale> <view> <name> <state…>: shaded sketch into 🗑️generated/m03/<name>.png.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
a="$1"; s="$2"; sc="$3"; v="$4"; n="$5"; shift 5
cd /Users/ueli/Documents/semio && repo capacity run --memory=900 -- node "$T/scripts/m03/shade.ts" "$a" "$s" "$sc" "$v" "$T/🗑️generated/m03/$n.png" "$@" 2>&1 | tail -3 | cut -c1-300
