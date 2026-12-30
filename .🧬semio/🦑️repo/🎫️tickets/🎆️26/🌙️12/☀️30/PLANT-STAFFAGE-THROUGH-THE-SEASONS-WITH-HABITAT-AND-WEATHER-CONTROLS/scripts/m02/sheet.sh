#!/bin/bash
# 🖼️ One contact sheet of the season preview through the render server: sheet.sh <asset> <season.json|-> <scale> <viewpoint> <stages> <out-name> [extra preview flags…]
# `-` reads the season file of the catalog. Writes T/🗑️generated/m02/<out-name>/*.png.
R=/Users/ueli/Documents/semio; S="$R/🎓️teaching/🏛️architecture/🧍️staffage"
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
asset="$1"; season="$2"; scale="$3"; viewpoint="$4"; stages="$5"; name="$6"; shift 6
[ "$season" = "-" ] && season="$S/🗂️catalog/🌳️vegetation/$asset/🍂️season/🔣️.json"
out="$T/🗑️generated/m02/$name"; rm -rf "$out"; cd "$R" || exit 1
"$T/render.sh" preview --asset "$asset" --season "$season" --scale "$scale" --view light-solid --viewpoint "$viewpoint" --stages "$stages" --bare --out "$out" "$@" 2>&1 | grep -v '^/' | grep -v '^Run ' | cut -c1-300
ls "$out"/*.png 2>/dev/null
