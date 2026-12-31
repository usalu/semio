#!/bin/sh
# Waits for a still running test-file process, records its result, then runs more cases: after.sh <pid> <name> <log-dir> <case>...
pid=$1; name=$2; out=$3; shift 3
while kill -0 "$pid" 2>/dev/null; do sleep 15; done
echo "$name exit=? $(date +%H:%M) $(grep -E '^\[test\] level=|parity failed|no oracle result' "$out/$name.log" | tr '\n' ' ' | cut -c1-400)" >> "$out/summary.txt"
exec "$(dirname "$0")/run.sh" "$out" "$@"
