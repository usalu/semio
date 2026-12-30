#!/bin/bash
# 👀️ look.ts under a capacity grant of 600 MB (it needs 220 to 380 MB for two to twelve seconds): look.sh <the arguments of look.ts…>
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
cd /Users/ueli/Documents/semio && repo capacity run --memory=600 -- node "$T/scripts/m08/look.ts" "$@" 2>&1 | grep -v "^\s*at " | cut -c1-300 | tail -4
