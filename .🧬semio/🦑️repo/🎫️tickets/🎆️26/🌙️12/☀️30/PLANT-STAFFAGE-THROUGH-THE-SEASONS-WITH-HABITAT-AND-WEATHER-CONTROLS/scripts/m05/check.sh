#!/bin/bash
# 🩺️ check.sh <asset> <season.json> [flags…]: the season check through the render server; prints the tail and keeps the log in 🗑️generated/m05/check-<asset>.txt.
R=/Users/ueli/Documents/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
asset="$1"; season="$2"; shift 2
cd "$R" && "$T/render.sh" check --asset "$asset" --season "$season" "$@" > "$T/🗑️generated/m05/check-$asset.txt" 2>&1
tail -14 "$T/🗑️generated/m05/check-$asset.txt" | cut -c1-460
