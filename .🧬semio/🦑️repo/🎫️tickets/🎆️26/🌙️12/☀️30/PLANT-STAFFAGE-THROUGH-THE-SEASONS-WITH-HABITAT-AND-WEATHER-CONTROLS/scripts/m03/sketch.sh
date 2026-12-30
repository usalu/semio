#!/bin/bash
# ✏️ sketch.sh <asset> <season.json> <scale> <name> [parts] [elevation|front|plan|all] [masses]: writes 🗑️generated/m03/<name>.png from sketch.ts, rasterised by sharp.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"; G="$T/🗑️generated/m03"
node "$T/scripts/m03/sketch.ts" "$1" "$2" "$3" "$G/$4.svg" "${5:-twigs,buds}" "${6:-elevation}" "$7" >/dev/null && cd /Users/ueli/Documents/semio && node "$T/scripts/m03/png.ts" "$G/$4.svg" "$G/$4.png" && echo "$G/$4.png"
