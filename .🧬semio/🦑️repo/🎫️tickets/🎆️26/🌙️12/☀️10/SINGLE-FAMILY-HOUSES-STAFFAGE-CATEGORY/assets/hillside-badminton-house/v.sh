#!/bin/zsh
# 🔁️ Regenerates the document and runs the fast validator through the shared slots; extra arguments go to r3-validate.ts.
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$K/assets/hillside-badminton-house" && python3 author-hillside-badminton-house.py > /dev/null || exit 1
cd "$T" && sh "$K/perfection/run.sh" $BUN r3-validate.ts --file "$K/assets/hillside-badminton-house/🔣️.json" "${@:---no-print}" 2>&1 | cut -c1-${CUT:-420} | awk '{k=$1" "$2; c[k]++; if(c[k]<=(ENVIRON["N"]?ENVIRON["N"]:3)) print} END{for(k in c) print c[k], k}'
