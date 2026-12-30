#!/bin/bash
# 🖼️ sheet.sh <asset> <season.json> <scale> <viewpoint> <stages> <out-name> [extra preview flags…]: one contact sheet into 🗑️generated/m07/<out-name>/ through the render server.
R=/Users/ueli/Documents/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
asset="$1"; season="$2"; scale="$3"; viewpoint="$4"; stages="$5"; name="$6"; shift 6
out="$T/🗑️generated/m07/$name"; rm -rf "$out"; cd "$R" || exit 1
"$T/render.sh" preview --asset "$asset" --season "$season" --scale "$scale" --view light-solid --viewpoint "$viewpoint" --stages "$stages" --bare --out "$out" "$@" 2>&1 | grep -v '^/'; ls "$out"/*.png
