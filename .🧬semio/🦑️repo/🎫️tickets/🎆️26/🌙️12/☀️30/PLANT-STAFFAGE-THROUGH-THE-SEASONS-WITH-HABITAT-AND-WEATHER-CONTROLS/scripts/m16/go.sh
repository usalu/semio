#!/bin/bash
# 🚀️ Builds the season file of a plant into the scratch folder, runs the static check and renders one contact sheet through the render server: go.sh <asset> [sheet args…]; "check" as second argument runs the full check instead; "only" skips build and static check.
T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS'
asset="$1"; shift
out="$T/🗑️generated/m16"
json="$out/$asset.json"
cd /Users/ueli/Documents/semio
if [ "$1" = "only" ]; then shift; else
  node "$T/scripts/m16/$asset.ts" "$json" | cut -c1-200 || exit 1
  if [ "$1" = "check" ]; then shift; "$T/render.sh" check --asset "$asset" --season "$json" "$@"; exit $?; fi
  "$T/render.sh" check --asset "$asset" --season "$json" --static || exit 1
fi
[ $# -eq 0 ] && exit 0
"$T/render.sh" preview --asset "$asset" --season "$json" --out "$out/$asset" --bare "$@"
