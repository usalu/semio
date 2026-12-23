#!/bin/sh
# 🔔️ Ends once the newest round of a check loop starts to compile or ends with anything but a missing manifest: round-event.sh <log-prefix>
here=$(cd "$(dirname "$0")" && pwd)
while :; do
  log=$(ls -t "$here/🗑️generated/rust-local/$1"[0-9]*.log | head -1)
  if grep -aqE '^ *(Checking|Compiling) ' "$log" || { grep -aq '^EXIT' "$log" && ! grep -aq '^EXIT 2 ' "$log"; }; then break; fi
  sleep 10
done
date; basename "$log"; tail -3 "$log" | cut -c1-400
