#!/bin/bash
# 🩺️ The season check on a draft through the render server: check.sh <asset> <season.json> [--static] [--attach] [--stage a,b] [--scale 50]
R=/Users/ueli/Documents/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
asset="$1"; season="$2"; shift 2; cd "$R" || exit 1
"$T/render.sh" check --asset "$asset" --season "$season" "$@" 2>&1
