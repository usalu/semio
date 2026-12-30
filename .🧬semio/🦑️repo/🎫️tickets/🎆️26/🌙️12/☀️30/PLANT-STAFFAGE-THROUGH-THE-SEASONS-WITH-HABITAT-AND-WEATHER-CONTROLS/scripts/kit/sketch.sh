#!/bin/bash
# ✏️ sketch.sh <asset> <season.json> <scale> <name> [parts] [elevation|front|plan|all]: writes 🗑️generated/kit/<name>.png (square, 1600 px) from sketch.ts via Quick Look.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"; G="$T/🗑️generated/kit"
node "$T/scripts/kit/sketch.ts" "$1" "$2" "$3" "$G/$4.svg" "${5:-twigs,buds}" "${6:-elevation}" && qlmanage -t -s 1600 -o "$G" "$G/$4.svg" >/dev/null 2>&1 && mv "$G/$4.svg.png" "$G/$4.png" && echo "$G/$4.png"
