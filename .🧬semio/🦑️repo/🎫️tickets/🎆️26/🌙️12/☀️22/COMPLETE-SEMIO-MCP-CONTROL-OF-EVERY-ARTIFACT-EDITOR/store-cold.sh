#!/bin/sh
# ⏱️ Cold opens of the 1, 7 and 32 edit cuts with the traced note model: sh store-cold.sh <gateway> [limit-ms]
T="$(cd "$(dirname "$0")" && pwd)"; ROOT=/Users/ueli/Documents/semio; G="$T/🗑️generated"
export SOAK_MODELS="$ROOT/.cache/native-mcp/local-models-trace/note/location.local-test.json" SOAK_CATALOG="$ROOT/.cache/native-mcp/final-src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" OPEN_LIMIT_MS="${2:-1900000}" SEMIO_LOAD_TRACE=1 SEMIO_RUNTIME_DIAGNOSTICS=1
for k in ${CUTS:-1 7 32}; do
  echo "== cut $k $(date +%T)"
  node "$T/load-series/open.mjs" "$G/store-cuts/cut$k" "$G/store-cold/open$k" "$1"
  grep -a "\[load-units\]\|semio-os-mcp\] load \|budget\|wall" "$G/store-cold/open$k/server.log" | cut -c1-600
  grep -a -c "\[load-trace\] poll [0-9]" "$G/store-cold/open$k/server.log"
  grep -a "\[load-trace\] poll [0-9]" "$G/store-cold/open$k/server.log" | tail -1 | cut -c1-120
done
