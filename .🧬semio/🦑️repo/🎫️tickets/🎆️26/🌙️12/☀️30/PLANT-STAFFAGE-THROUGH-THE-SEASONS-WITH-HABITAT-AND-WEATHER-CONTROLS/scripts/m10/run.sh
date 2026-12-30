#!/bin/bash
# 🏃️ check|sheet for a plant of m10 through the render server: `run.sh check <asset> [args…]`, `run.sh sheet <asset> <name> [preview args…]` (a draft 🗑️generated/m10/<asset>.json is used when present, else the catalog).
R=/Users/ueli/Documents/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
mode="$1"; asset="$2"; shift 2
draft="$T/🗑️generated/m10/$asset.json"
season=(); [ -f "$draft" ] && season=(--season "$draft")
cd "$R" || exit 1
if [ "$mode" = check ]; then
  "$T/render.sh" check --asset "$asset" "${season[@]}" "$@"
else
  name="$1"; shift
  "$T/render.sh" preview --asset "$asset" "${season[@]}" --view light-solid --out "$T/🗑️generated/m10/$asset-$name" "$@"
fi
