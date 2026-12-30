#!/bin/bash
# ✏️ sk.sh <asset> <season.json> <scale> <name> [parts]: the four-up sketch as 🗑️generated/m07/<name>.png (1800 px).
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"; G="$T/🗑️generated/m07"
node "$T/scripts/m07/sketch.ts" "$1" "$2" "$3" "$G/$4.svg" "${5:-twigs,spurs,buds}" && qlmanage -t -s 1800 -o "$G" "$G/$4.svg" >/dev/null 2>&1 && mv "$G/$4.svg.png" "$G/$4.png" && rm -f "$G/$4.svg" && echo "$G/$4.png"
