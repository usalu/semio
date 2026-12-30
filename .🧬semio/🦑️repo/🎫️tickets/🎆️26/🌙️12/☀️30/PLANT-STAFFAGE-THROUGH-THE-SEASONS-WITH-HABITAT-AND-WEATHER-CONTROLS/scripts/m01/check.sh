#!/bin/bash
# 🩺️ check.sh <asset> <season.json> [flags…]: the season check through the render server (add --static --attach for the file rules and what hangs in the air).
R=/Users/ueli/Documents/semio; T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
asset="$1"; season="$2"; shift 2
cd "$R" && "$T/render.sh" check --asset "$asset" --season "$season" "$@"
