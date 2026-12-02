#!/bin/sh
# 🧊️ Runs the measured volume rules: `sh volumes.sh <asset-id> [<asset-id> …] [--measures]`.
cd /Users/ueli/Documents/semio && repo tools exec bun -- ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/VOLLEYBALL-TEACHING-WEBSITE-WITH-5-1-ROTATION-SIMULATION/🧰️scripts/ball-net/volumes.ts" "$@" 2>&1 | grep -v "^\[capacity\]\|^\[repo\]\|^\[tools\]"
