#!/bin/sh
# usage: after.sh <asset> <clip> <tag> : really exports one clip under the capacity gate and re-evaluates every frame against the written JSON
cd "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/📦️packages/🟦️typescript"
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🗑️generated/sonnet-long-clips"; P="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🧰️sonnet-long-clips"; B="/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
python3 "$P/gate.py" 2000 "$G/after-$3.json" -- "$B" "$P/export.ts" "$1" "$2" "$G/out/$3" > "$G/after-$3.out" 2>&1
f=$(find "$G/out/$3" -name "*.clip.json" | head -1)
python3 "$P/gate.py" 1350 "$G/verify-$3.json" -- "$B" "$P/verify.ts" "$1" "$2" "$f" > "$G/verify-$3.out" 2>&1
echo done >> "$G/verify-$3.out"
