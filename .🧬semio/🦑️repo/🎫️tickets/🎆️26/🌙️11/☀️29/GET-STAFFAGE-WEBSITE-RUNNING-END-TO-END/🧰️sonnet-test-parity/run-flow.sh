#!/bin/bash
cd /Users/ueli/Documents/semio || exit 1
T="🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests"
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🗑️generated/sonnet-test-parity/long"
until grep -q "^exit " "$G/dwg-wasm-build.log" 2>/dev/null; do sleep 15; done
for n in 🌊️flow-exports 🧊️chain-state; do
  s=$(date +%s); timeout 2700 repo test-file --level=long "$T/$n/🥒️.feature" > "$G/$n.run.log" 2>&1; echo "exit $? secs $(( $(date +%s)-s ))" >> "$G/$n.run.log"
done
