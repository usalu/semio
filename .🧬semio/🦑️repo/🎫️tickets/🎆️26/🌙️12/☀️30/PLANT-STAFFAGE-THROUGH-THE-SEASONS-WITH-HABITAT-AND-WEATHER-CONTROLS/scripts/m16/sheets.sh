#!/bin/bash
# 🖼️ Renders the sheets a finished plant must be looked at in, one after the other through the render server, from its scratch season file, then runs the full check: sheets.sh <asset> <style>
T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS'
asset="$1"; style="$2"
go="$T/scripts/m16/go.sh"
for v in front plan axonometric; do "$go" "$asset" only --stages all --scale 50 --viewpoint $v; done
for s in 100 200 500; do for v in elevation plan; do "$go" "$asset" only --stages all --scale $s --viewpoint $v; done; done
"$go" "$asset" only --stages all --scale 50 --viewpoint elevation --style "$style"
"$go" "$asset" only --stages all --scale 50 --viewpoint elevation --snow 1
"$go" "$asset" check --quiet > "$T/🗑️generated/m16/$asset-check.txt" 2>&1
echo "sheets of $asset done"
