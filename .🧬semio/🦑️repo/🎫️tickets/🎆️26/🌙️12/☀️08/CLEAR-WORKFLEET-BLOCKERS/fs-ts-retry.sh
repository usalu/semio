#!/bin/sh
cd /Users/ueli/Documents/semio || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fs"
mkdir -p "$G"
F="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/🧪️tests/🟦️.ts"
n=0
while [ $n -lt 40 ]; do
  n=$((n+1))
  SEMIO_LANGUAGE=en repo test-file "$F" > "$G/ts-$n.log" 2>&1; c=$?
  echo "attempt $n exit $c $(date +%H:%M)" >> "$G/ts-retry.status"
  [ $c -eq 0 ] && break
  sleep 300
done
