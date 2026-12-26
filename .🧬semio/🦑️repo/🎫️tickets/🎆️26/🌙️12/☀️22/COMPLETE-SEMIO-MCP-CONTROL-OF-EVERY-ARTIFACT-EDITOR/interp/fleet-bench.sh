#!/bin/sh
# 🛰️ The interpreter laws with their printed rates on a fleet worker, baseline clone then changed clone: sh fleet-bench.sh
# Waits for a worker with room. Logs: 🗑️generated/interp/{before,after}.log
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; G="$T/🗑️generated/interp"; mkdir -p "$G"
for pair in before:interp-base after:interp-src; do
  name="${pair%%:*}"; source="$PWD/.cache/native-mcp/${pair##*:}"
  for attempt in $(seq 1 40); do
    repo fleet run --on=any cargo carried --source="$source" --action=test --configuration=prototype --packages=semio-plugin-interpreter-core-laws --output="$G/$name" --memory=2600 . > "$G/$name.log" 2>&1
    code=$?
    grep -q "no worker could take\|no eligible worker\|not-serving\|headroom" "$G/$name.log" && [ "$code" -ne 0 ] || break
    sleep 90
  done
  echo "exit $code after $attempt attempt(s)" >> "$G/$name.log"
  echo "$name: exit $code, attempts $attempt"
done
