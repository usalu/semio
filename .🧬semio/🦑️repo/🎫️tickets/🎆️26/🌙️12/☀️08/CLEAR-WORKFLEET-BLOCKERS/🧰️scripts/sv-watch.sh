#!/bin/bash
M="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
while true; do for f in "$M/🔁️replica/🛟️supervisor/🟦️.ts" "$M/🛡️resilience/🟦️.ts" "$M/🔁️replica/🟦️.ts"; do c=$(grep -c -E "directiveVerdictV1|latchedSince" "$f"); echo "$(date +%T) $c $(stat -f %Sm -t %T "$f") $(basename $(dirname "$f"))"; done; sleep 3; done
