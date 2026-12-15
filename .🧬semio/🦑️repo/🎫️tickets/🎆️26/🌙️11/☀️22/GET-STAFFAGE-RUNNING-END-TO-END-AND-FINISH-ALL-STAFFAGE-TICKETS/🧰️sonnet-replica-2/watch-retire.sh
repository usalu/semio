#!/bin/sh
BUN=$(ls /Users/ueli/Library/Caches/semio/runtimes/bun/*/bun | head -1)
R=/Users/ueli/Documents/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS"
while :; do
  if grep -q '"retired":true' /Volumes/semio-store/v1/origins/g1-m03/retired.json 2>/dev/null; then
    date -u +%FT%TZ >> "$T/🗑️generated/sonnet-replica-2/watch-retire.log"
    SEMIO_STORE=/Volumes/semio-store "$BUN" "$T/🧰️replica/sw-retire.ts" g1-m03 undo >> "$T/🗑️generated/sonnet-replica-2/watch-retire.log" 2>&1
  fi
  sleep 20
done
