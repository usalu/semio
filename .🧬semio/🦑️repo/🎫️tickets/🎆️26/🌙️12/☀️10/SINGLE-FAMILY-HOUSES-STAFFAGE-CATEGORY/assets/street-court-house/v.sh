#!/bin/zsh
# usage: v.sh [probe|full] [extra validator args]
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
H="${0:A:h}"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
which=$1; shift
if [[ $which == probe ]]; then C="$H/🔣️.json"; else C="$H/🔣️.json"; fi
cd "$T" && $BUN r3-validate.ts --file "$C" "$@" 2>&1 | cut -c1-${WIDTH:-600} | awk '{k=$1" "$2; c[k]++; if (c[k]<='${MAXN:-3}') print} END {for (k in c) if (c[k]>'${MAXN:-3}') print "  ("c[k]" x "k")"}'
