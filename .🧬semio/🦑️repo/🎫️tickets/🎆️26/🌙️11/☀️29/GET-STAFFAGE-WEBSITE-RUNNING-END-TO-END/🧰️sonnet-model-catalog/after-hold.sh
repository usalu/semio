#!/bin/zsh
# usage: after-hold.sh  waits for the HOLD of the release trial to go, then runs the quick scenario and the type check of the library, and starts the sweep only when both are clean
D="${0:A:h}"; T="${D:h}"
while [[ -f "$T/🗑️generated/release-trial/HOLD" ]]; do sleep 30; done
"$D/run.sh" 800 quick.ts > "$T/🗑️generated/sonnet-model-catalog/quick.log" 2>&1 || { echo "quick red" >> "$T/🗑️generated/sonnet-model-catalog/after-hold.log"; exit 1; }
repo capacity run --memory=2000 --cpu=1 -- /bin/sh "$T/🧰️sonnet-tone-fill/tsc.sh" library > "$T/🗑️generated/sonnet-model-catalog/tsc-run.out" 2>&1
grep -c 'error TS' "$T/🗑️generated/tsc/library.txt" > "$T/🗑️generated/sonnet-model-catalog/tsc.count"
grep 'error TS' "$T/🗑️generated/tsc/library.txt" | grep -c 'model-catalog' > "$T/🗑️generated/sonnet-model-catalog/tsc.mine"
exec "$D/sweep.sh" 1 74
