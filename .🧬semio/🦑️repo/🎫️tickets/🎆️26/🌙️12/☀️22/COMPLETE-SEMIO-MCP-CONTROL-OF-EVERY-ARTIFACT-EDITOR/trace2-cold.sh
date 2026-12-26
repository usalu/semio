#!/bin/sh
# 🔬️ Cold opens of the 0, 1 and 7 edit cuts with the note and gateway of the second load trace, output into 🗑️generated/trace2: sh trace2-cold.sh
T="$(cd "$(dirname "$0")" && pwd)"; ROOT=/Users/ueli/Documents/semio; G="$T/🗑️generated"; O="$G/trace2"; mkdir -p "$O"
export SOAK_MODELS="$ROOT/.cache/native-mcp/local-models-trace2/note/location.local-test.json" SOAK_CATALOG="$ROOT/.cache/native-mcp/final-src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" OPEN_LIMIT_MS=1900000 SEMIO_LOAD_TRACE=1 SEMIO_RUNTIME_DIAGNOSTICS=1
gateway="$ROOT/.cache/native-mcp/gateway-final-trace-2"
[ -d "$G/store-cuts/cut0" ] || node "$T/trace2-cut0.mjs" "$G/store-cuts/cut0" "$gateway"
for k in ${CUTS:-0 1 7}; do
  echo "== cut $k $(date +%T)"
  node "$T/load-series/open.mjs" "$G/store-cuts/cut$k" "$O/open$k" "$gateway"
  grep -a "\[load-units\]" "$O/open$k/server.log" | grep -v "parent decode starts" | cut -c1-600
  grep -a "\[load-trace\] poll [0-9]" "$O/open$k/server.log" | tail -1 | cut -c1-120
done
