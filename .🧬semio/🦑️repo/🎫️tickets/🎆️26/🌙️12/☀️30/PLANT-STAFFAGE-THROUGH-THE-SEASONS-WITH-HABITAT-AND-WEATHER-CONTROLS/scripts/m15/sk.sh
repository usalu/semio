#!/bin/bash
# ✏️ sketch.ts under a capacity grant: sk.sh <asset> <scale> <view> <name> <stage[@progress]>… → 🗑️generated/m15/<name>.png; env K, BOX pass through.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"; G="$T/🗑️generated/m15"
asset="$1"; scale="$2"; view="$3"; name="$4"; shift 4
cd /Users/ueli/Documents/semio; BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); repo capacity run --memory=700 -- "$BUN" "$T/scripts/m15/sketch.ts" "$asset" "$G/$asset.json" "$scale" "$view" "$G/$name.png" "$@" 2>&1 | tail -2 | cut -c1-200
