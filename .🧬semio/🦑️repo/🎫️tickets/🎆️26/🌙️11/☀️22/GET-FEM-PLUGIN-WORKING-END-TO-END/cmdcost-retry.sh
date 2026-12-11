#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
cd "$T" || exit 2
for attempt in 1 2 3 4 5 6 7 8; do
  ./cmdcost-test.sh "$@"
  if grep -q "^rc=0" "$T/🗑️generated/cmdcost-$LABEL.log"; then exit 0; fi
  if grep -q "^error\[E\|^error: could not compile" "$T/🗑️generated/cmdcost-$LABEL.log" && grep -q "semio-s-artifact-fem-3d-editor\|command-cost" "$T/🗑️generated/cmdcost-$LABEL.log"; then exit 1; fi
  sleep 150
done
