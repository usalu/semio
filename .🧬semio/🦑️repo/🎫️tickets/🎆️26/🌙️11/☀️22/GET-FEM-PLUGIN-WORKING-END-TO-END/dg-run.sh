#!/bin/bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated/dg"; n="$1"; dim="$2"; shift 2
for attempt in $(seq 1 30); do
  bash "$T/dg-test.sh" "$dim" "$G/$n.log" "$@"
  if grep -q "could not compile" "$G/$n.log"; then echo "$n attempt $attempt $(date +%T)" >> "$G/attempts.txt"; sleep 100; else break; fi
done
echo done > "$G/$n.done"
