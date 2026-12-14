#!/bin/bash
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS"
for c in "$T"/🗑️generated/sonnet-suites/chunk-*; do
  "$T/🧰️sonnet-suites/run-batch.sh" "$1" "$(basename $c)" $(cat "$c")
done
echo done > "$T/🗑️generated/sonnet-suites/run-all.$1.done"
