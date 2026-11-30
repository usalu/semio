#!/usr/bin/env bash
cd /home/deck/semio
export PUZZLE_COMPONENT_RELINK=1 PUZZLE_HUB_CODEGEN_UNITS=64
G="/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated"
n=7
for attempt in 1 2; do
  while ps -eo args | grep -q "[l]close3-deps-$n.log"; do sleep 20; done
  grep -aq "dependency phase complete" "$G/lclose3-deps-$n.cap.log" 2>/dev/null && exit 0
  n=$((n+1))
  repo capacity run --memory=3000 -- timeout 21600 bash "/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/lguest-deps.sh" "$G/lclose3-deps-$n.log" > "$G/lclose3-deps-$n.cap.log" 2>&1
  if grep -aq "dependency phase complete" "$G/lclose3-deps-$n.cap.log"; then repo capacity run --memory=4000 -- timeout 21600 bash "/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/lguest-build.sh" > "$G/lclose3-final-$((n-1)).log" 2>&1; exit 0; fi
done
