#!/bin/bash
# 👀️ look.sh <asset> <season.json> <scale> <name> <stages> [view] [snow]: the fast engine-free look of m06 (scripts/m06/look.ts) into 🗑️generated/m02/<name>.png; env SIZE, CROP as there.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"; G="$T/🗑️generated/m02"
node "$T/scripts/m06/look.ts" "$1" "$2" "$3" "$G/$4.svg" "$5" "${6:-elevation}" "$7" >/dev/null && qlmanage -t -s "${SIZE:-2000}" -o "$G" "$G/$4.svg" >/dev/null 2>&1 && mv "$G/$4.svg.png" "$G/$4.png" && rm -f "$G/$4.svg" && echo "$G/$4.png"
