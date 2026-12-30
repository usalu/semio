#!/bin/bash
# 👁️ look.sh <asset> <season.json> <scale> <stage:progress,…> <views> <name> [weather] [zoom]: writes 🗑️generated/m05/<name>.png via look.ts and Quick Look.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
node "$T/scripts/m05/look.ts" "$1" "$2" "$3" "$4" "$5" "$T/🗑️generated/m05/$6.svg" "${7:-}" "${8:-}" >/dev/null && qlmanage -t -s "${SIZE:-2000}" -o "$T/🗑️generated/m05" "$T/🗑️generated/m05/$6.svg" >/dev/null 2>&1 && mv "$T/🗑️generated/m05/$6.svg.png" "$T/🗑️generated/m05/$6.png" && echo "$T/🗑️generated/m05/$6.png"
