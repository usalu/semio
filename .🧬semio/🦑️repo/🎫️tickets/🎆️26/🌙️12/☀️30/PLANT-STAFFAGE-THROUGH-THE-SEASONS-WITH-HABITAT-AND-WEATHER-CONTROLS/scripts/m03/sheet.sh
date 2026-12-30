#!/bin/bash
# 🖼️ One contact sheet through the render server: sheet.sh <asset> <season.json> <scale> <viewpoint> <stages> <out-name> [extra preview flags…] writes 🗑️generated/m03/<out-name>/*.png.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
asset="$1"; season="$2"; scale="$3"; viewpoint="$4"; stages="$5"; name="$6"; shift 6
out="$T/🗑️generated/m03/$name"; cd /Users/ueli/Documents/semio || exit 1
"$T/render.sh" preview --asset "$asset" --season "$season" --scale "$scale" --view light-solid --viewpoint "$viewpoint" --stages "$stages" --bare --out "$out" "$@" 2>&1 | grep -v '^/' | cut -c1-300; ls "$out"/*.png 2>/dev/null
