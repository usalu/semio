#!/bin/sh
# 🔁 Reruns the restock cargo law until a build is not interrupted by a peer's SIGTERM (max 6 tries).
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
for i in 1 2 3 4 5 6; do
  "$T/restock-command-cancel-cargo.sh" "$@"
  grep -q "SIGTERM" "$T/🗑️generated/restock-command-cancel-$1.log" || break
  sleep 30
done
