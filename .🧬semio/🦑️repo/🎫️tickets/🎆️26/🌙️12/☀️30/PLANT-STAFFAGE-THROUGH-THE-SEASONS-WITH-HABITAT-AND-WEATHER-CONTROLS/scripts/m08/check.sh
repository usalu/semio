#!/bin/bash
# 🩺️ Season check through the render server: check.sh <asset> <season.json> [more check flags…]
R=/Users/ueli/Documents/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
asset="$1"; season="$2"; shift 2
cd "$R" && "$T/render.sh" check --asset "$asset" --season "$season" "$@" 2>&1 | cut -c1-400
