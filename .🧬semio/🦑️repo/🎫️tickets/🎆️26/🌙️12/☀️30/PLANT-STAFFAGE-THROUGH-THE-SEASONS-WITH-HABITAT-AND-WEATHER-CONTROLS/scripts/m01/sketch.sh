#!/bin/bash
# ✏️ sketch.sh <asset> <season.json> <scale> <name> [parts] [elevation|front|plan] [zoom]: writes 🗑️generated/m01/<name>.png (1800 px) with sketch.ts.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"; G="$T/🗑️generated/m01"
node "$T/scripts/m01/sketch.ts" "$1" "$2" "$3" "$G/$4.svg" "${5:-twigs,buds}" "${6:-elevation}" $7 >/dev/null && qlmanage -t -s 1800 -o "$G" "$G/$4.svg" >/dev/null 2>&1 && mv "$G/$4.svg.png" "$G/$4.png" && echo "$G/$4.png"
