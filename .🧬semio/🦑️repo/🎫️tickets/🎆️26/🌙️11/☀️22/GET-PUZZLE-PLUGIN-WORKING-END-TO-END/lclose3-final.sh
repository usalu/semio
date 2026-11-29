#!/usr/bin/env bash
cd /home/deck/semio
export PUZZLE_COMPONENT_RELINK=1 PUZZLE_HUB_CODEGEN_UNITS=64
G="/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated"
until grep -aqE "dependency phase complete|^error: could not|^error\[" "$G/lclose3-deps-4.log"; do sleep 3; done
grep -aq "dependency phase complete" "$G/lclose3-deps-4.log" || exit 1
exec repo capacity run --memory=6500 -- timeout 21600 bash "/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/lguest-build.sh" > "$G/lclose3-final-1.log" 2>&1
