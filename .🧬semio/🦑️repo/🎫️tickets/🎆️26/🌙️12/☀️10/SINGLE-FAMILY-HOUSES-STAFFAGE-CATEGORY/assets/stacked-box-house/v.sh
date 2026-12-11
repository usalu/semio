#!/bin/sh
# Regenerates the document and runs r3-validate.ts on it with the given options, printing a digest (first lines per code, counts).
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
N=${N:-2}; W=${W:-330}
[ -n "$NOGEN" ] || python3 "$K/assets/stacked-box-house/author-stacked-box-house.py" | cut -c1-200 || exit 1
cd "$T" && $BUN r3-validate.ts --file "$K/assets/stacked-box-house/🔣️.json" "$@" 2>&1 | grep -v 'house-tag-missing' | cut -c1-$W | awk -v n=$N '{k=$1" "$2; c[k]++; if(c[k]<=n) print} END{for(k in c) print c[k], k}'
