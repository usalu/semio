#!/bin/sh
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsmonitor GIT_CONFIG_VALUE_0=false
# 📏️ typecheck-7-middle.sh <label>...: the peak of each configuration in 🗑️generated/sets/<label>/native.json, twice, one run at a time through bounded.py with 768 MB, and only while less than 20 GB of swap are used and the load is below 100. Run from the repository root.
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; G="$T/🗑️generated/sets"
for label in "$@"; do for round in 1 2; do
 while [ "$(sysctl -n vm.swapusage | sed -E 's/.*used = ([0-9]+).*/\1/')" -ge 20480 ] || [ "$(sysctl -n vm.loadavg | sed -E 's/^\{ ([0-9]+).*/\1/')" -ge 100 ]; do sleep 60; done
 python3 -I "$T/../FAST-LANDINGS-AND-TESTS/bounded.py" --memory=768 --minutes=10 -- /usr/bin/time -l /usr/bin/env GOMEMLIMIT=700MiB node_modules/@typescript/typescript-darwin-arm64/lib/tsc -p "$G/$label/native.json" --checkers 1 --extendedDiagnostics > "$G/$label-$round.log" 2>&1
 echo "$label round $round exit $? loaded $(awk '/^Files:/{print $2}' "$G/$label-$round.log") peak $(awk '/peak memory footprint/{print int($1/1048576)}' "$G/$label-$round.log") seconds $(awk '/^Total time:/{print $3}' "$G/$label-$round.log") $(grep -o '\[bounded\] ENDED: [0-9]* MB' "$G/$label-$round.log")"
done; done
