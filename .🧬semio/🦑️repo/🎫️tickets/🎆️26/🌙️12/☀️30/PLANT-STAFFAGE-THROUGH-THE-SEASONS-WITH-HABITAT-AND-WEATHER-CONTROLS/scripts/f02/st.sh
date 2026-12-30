#!/bin/bash
# 🔭️ st.sh <asset> <season.json|-> <scale> <name> <stages> [progress]: the rough stage picture (elevation over plan) as 🗑️generated/f02/<name>.png; "-" reads the catalog file.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"; G="$T/🗑️generated/f02"
f="$2"; [ "$f" = "-" ] && f="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/$1/🍂️season/🔣️.json"
node "$T/scripts/f02/stage.ts" "$1" "$f" "$3" "$G/$4.svg" "$5" "${6:-0.5}" >/dev/null && qlmanage -t -s 2400 -o "$G" "$G/$4.svg" >/dev/null 2>&1 && mv "$G/$4.svg.png" "$G/$4.png" && rm -f "$G/$4.svg" && echo "$G/$4.png"
