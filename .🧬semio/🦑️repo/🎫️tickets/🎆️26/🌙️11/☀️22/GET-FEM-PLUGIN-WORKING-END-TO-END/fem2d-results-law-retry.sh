#!/usr/bin/env bash
# 🔁️ Retries fem2d-results-law.sh every 3 minutes while peers' half-finished edits break the compile. Usage: fem2d-results-law-retry.sh <2d|3d> <filter>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
for attempt in $(seq 1 30); do
  "$T/fem2d-results-law.sh" "$1" "$2"
  if grep -aq "^error\(\[\|:\)" "$T/🗑️generated/rs2/law-$1.log" && ! grep -aq "test result\|panicked" "$T/🗑️generated/rs2/law-$1.log"; then sleep 180; else break; fi
done
