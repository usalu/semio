#!/bin/bash
# 🩺️ check.sh <asset> <season.json> [more check flags…]: the season check from the render server.
R=/Users/ueli/Documents/semio; T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
a="$1"; s="$2"; shift 2
cd "$R" && "$T/render.sh" check --asset "$a" --season "$s" "$@" 2>&1
