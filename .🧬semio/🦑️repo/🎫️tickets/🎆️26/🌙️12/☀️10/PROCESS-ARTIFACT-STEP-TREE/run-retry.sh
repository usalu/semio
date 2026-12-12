#!/bin/bash
# Runs each cargo test target sequentially, retrying (up to 6x) on transient source-boundary or no-space failures; results under 🗑️generated.
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/PROCESS-ARTIFACT-STEP-TREE"
for target in "$@"; do
  name=$(echo $target | tr ' -' '__')
  for attempt in 1 2 3 4 5 6; do
    ${REPO:-repo} cargo --store=shared --configuration=prototype -- test $target > "$T/🗑️generated/retry-$$.log" 2>&1
    grep -q -E "exceeds its source boundary|No space left on device|os error 28|NOT RUN \(capacity|has no manifest|could not find .Cargo.toml." "$T/🗑️generated/retry-$$.log" || break
    echo "retry $attempt $target"
    sleep 240
  done
  cp "$T/🗑️generated/retry-$$.log" "$T/🗑️generated/result-$name.log"
done
echo DONE
