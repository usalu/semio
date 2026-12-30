#!/bin/bash
# 🖼️ sheet.sh <asset> <season.json> <out> <scale> <viewpoint> <stages> [more preview flags…]: one contact sheet from the render server.
R=/Users/ueli/Documents/semio; T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
a="$1"; s="$2"; o="$3"; sc="$4"; vp="$5"; st="$6"; shift 6
cd "$R" && "$T/render.sh" preview --asset "$a" --season "$s" --scale "$sc" --view light-solid --viewpoint "$vp" --stages "$st" --out "$o" "$@" 2>&1 | grep -E "refused|rror"; true
