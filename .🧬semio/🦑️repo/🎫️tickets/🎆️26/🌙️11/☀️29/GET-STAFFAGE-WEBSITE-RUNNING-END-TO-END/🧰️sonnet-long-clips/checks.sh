#!/bin/sh
# usage: checks.sh : the per-frame check of colour, glyph and bone tracks of real clips, each under the capacity gate
cd "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/📦️packages/🟦️typescript"
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🗑️generated/sonnet-long-clips"; P="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🧰️sonnet-long-clips"; B="/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
run() { python3 "$P/gate.py" 1350 "$G/check-$1-$2.json" -- "$B" "$P/check.ts" "$1" "$2" "$3" > "$G/check-$1-$2.out" 2>&1; }
sh "$P/after.sh" electric-kettle boil kettle
run electric-kettle boil thermal,forces,moments,light-solid
run courier-with-hand-truck push-walk forces,moments,thermal
run cantilever-balcony moving-point-load forces,moments
run patio-heater ignite-and-warm-up thermal,forces,moments
run patio-heater turn-down-and-shut-off thermal,forces
run mvhr-unit day-cycle thermal,forces
run used-tumble-dryer drying-cycle thermal,forces
echo alldone > "$G/checks-all.txt"
