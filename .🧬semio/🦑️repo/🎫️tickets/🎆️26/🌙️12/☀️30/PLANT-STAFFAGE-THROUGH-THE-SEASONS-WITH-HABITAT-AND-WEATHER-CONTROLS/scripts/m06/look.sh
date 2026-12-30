#!/bin/bash
# 👀️ look.sh <asset> <season.json> <scale> <name> <stages> [view] [snow]: writes 🗑️generated/m06/<name>.png from look.ts via sharp-free Quick Look.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"; G="$T/🗑️generated/m06"
node "$T/scripts/m06/look.ts" "$1" "$2" "$3" "$G/$4.svg" "$5" "${6:-elevation}" "$7" >/dev/null && qlmanage -t -s "${SIZE:-2000}" -o "$G" "$G/$4.svg" >/dev/null 2>&1 && mv "$G/$4.svg.png" "$G/$4.png" && echo "$G/$4.png"
