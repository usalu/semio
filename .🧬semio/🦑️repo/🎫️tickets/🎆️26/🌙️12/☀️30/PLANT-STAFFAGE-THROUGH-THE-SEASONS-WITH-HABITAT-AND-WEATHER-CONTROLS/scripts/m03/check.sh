#!/bin/bash
# 🩺️ check.sh <asset> <season.json> [more check flags…]: the season check through the render server.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
a="$1"; s="$2"; shift 2
cd /Users/ueli/Documents/semio && "$T/render.sh" check --asset "$a" --season "$s" "$@" 2>&1
