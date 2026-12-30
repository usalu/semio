#!/bin/bash
# 🩺️ check.sh <asset> <season.json> [more check flags…]: the season check through the render server.
R=/Users/ueli/Documents/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
asset="$1"; season="$2"; shift 2; cd "$R" || exit 1
"$T/render.sh" check --asset "$asset" --season "$season" "$@" 2>&1
