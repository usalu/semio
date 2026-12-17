#!/usr/bin/env bash
# 🌊️ Runs one flow host cargo test selection with retries while the host refuses for memory or disk (no "test result" line); logs to 🗑️generated/flow-laws/$1.log; the remaining arguments follow `repo cargo ... -- test`.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END/🗑️generated/flow-laws"
name="$1"; shift
cd /Users/ueli/Documents/semio || exit 2
for i in $(seq 1 30); do
  repo capacity run --memory="${MEM:-1200}" -- repo cargo --store=shared --configuration=prototype -- test "$@" > "$T/$name.log" 2>&1
  if grep -aq "^test result" "$T/$name.log" || grep -aq "^error\[E" "$T/$name.log"; then break; fi
  sleep 45
done
echo "DONE" >> "$T/$name.log"
