#!/usr/bin/env bash
cd /home/deck/semio
export PUZZLE_COMPONENT_RELINK=1 PUZZLE_HUB_CODEGEN_UNITS=64
while :; do
  until [ "$(free -m | awk '/Mem:/{print $7}')" -ge 7000 ] && repo capacity status 2>&1 | grep -q ' 0 waiting'; do sleep 30; done
  repo capacity run --memory=6500 -- timeout 21600 bash "/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/lguest-build.sh" > "/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated/lclose2-relink-1.log" 2>&1 && exit 0
  grep -q "needs at least" "/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated/lclose2-relink-1.log" || exit 1
  sleep 120
done
