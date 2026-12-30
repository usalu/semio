#!/bin/bash
# 🩺️ Season check of a season file through the render server: check.sh <asset> <season.json> [more check arguments]
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
asset="$1"; season="$2"; shift 2
cd /Users/ueli/Documents/semio && "$T/render.sh" check --asset "$asset" --season "$season" "$@" 2>&1
