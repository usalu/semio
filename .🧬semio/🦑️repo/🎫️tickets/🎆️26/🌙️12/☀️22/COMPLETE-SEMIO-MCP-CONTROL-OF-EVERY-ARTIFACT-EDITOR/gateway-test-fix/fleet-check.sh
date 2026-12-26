#!/bin/sh
# 🛰️ Test builds of the gateway crates on a fleet worker, from the clone gatewaytest-src: sh fleet-check.sh [check|test]
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; G="$T/🗑️generated/gateway-test"; action="${1:-check}"; mkdir -p "$G"
for attempt in $(seq 1 30); do
  repo fleet run --on=any cargo carried --source="$PWD/.cache/native-mcp/gatewaytest-src" --action="$action" --configuration=prototype --packages=semio-os-mcp,semio-os-mcp-plugin-runtime --lib --tests --output="$G/$action" --memory=2600 . > "$G/$action.log" 2>&1
  code=$?
  [ "$code" -ne 0 ] && grep -q "no worker could take\|no eligible worker\|not-serving\|headroom" "$G/$action.log" || break
  sleep 90
done
echo "exit $code after $attempt attempt(s)" | tee -a "$G/$action.log"
