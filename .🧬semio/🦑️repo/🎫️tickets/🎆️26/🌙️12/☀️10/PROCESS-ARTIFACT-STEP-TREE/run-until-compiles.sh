#!/bin/bash
# Retries the tree test target until the model crate passes the source-boundary check; logs under 🗑️generated.
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/PROCESS-ARTIFACT-STEP-TREE"
for target in "$@"; do
  while true; do
    repo capacity run --memory=5500 -- repo cargo --store=shared --configuration=prototype -- test $target > "$T/🗑️generated/run-$$.log" 2>&1
    if grep -q "exceeds its source boundary" "$T/🗑️generated/run-$$.log"; then sleep 180; continue; fi
    break
  done
  cp "$T/🗑️generated/run-$$.log" "$T/🗑️generated/result-$(echo $target | tr ' -' '__').log"
done
echo DONE
