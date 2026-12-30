#!/bin/bash
# 🖼️ Contact sheet of a season file through the render server: [STAGES=a,b] sheet.sh <asset> <season.json> <tag> <scale> <viewpoint> [more preview arguments]
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
asset="$1"; season="$2"; tag="$3"; scale="$4"; viewpoint="$5"; shift 5
out="$T/🗑️generated/m12/$asset/$tag"
mkdir -p "$out"
cd /Users/ueli/Documents/semio && "$T/render.sh" preview --asset "$asset" --season "$season" --scale "$scale" --view light-solid --viewpoint "$viewpoint" --stages "${STAGES:-all}" --bare --out "$out" "$@" 2>&1 | grep -v "^/Users"
ls "$out"/*.png | tail -1
