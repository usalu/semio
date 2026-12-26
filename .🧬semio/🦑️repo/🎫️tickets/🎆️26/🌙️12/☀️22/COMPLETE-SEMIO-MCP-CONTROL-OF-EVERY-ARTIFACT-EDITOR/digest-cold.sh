#!/bin/sh
# ⏱️ Cold opens with the note that hashes 64 bytes a step, over gateway-final-trace-2, with time, units, their split and the machine's load: sh digest-cold.sh [models name] [cut …]; output below 🗑️generated/digest/<models name>
T="$(cd "$(dirname "$0")" && pwd)"; ROOT=/Users/ueli/Documents/semio; G="$T/🗑️generated"; models="${1:-digest}"; [ $# -eq 0 ] || shift
O="$G/digest/$models"; mkdir -p "$O"
export SOAK_MODELS="$ROOT/.cache/native-mcp/local-models-$models/note/location.local-test.json" SOAK_CATALOG="$ROOT/.cache/native-mcp/final-src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" OPEN_LIMIT_MS=2400000 SEMIO_LOAD_TRACE=1
gateway="$ROOT/.cache/native-mcp/gateway-final-trace-2"
for k in ${*:-0 1 7 32 120}; do
  from="$G/store-cuts/cut$k"; [ "$k" != 120 ] || from="$G/runtime/proof-120-edits/space"
  echo "== cut $k $(date +%T) load $(sysctl -n vm.loadavg) swap $(sysctl -n vm.swapusage | sed 's/.*used = \([^ ]*\).*/\1/')"
  node "$T/load-series/open.mjs" "$from" "$O/open$k" "$gateway"
  python3 "$T/digest-split.py" "$O/open$k/server.log"
  echo "load after $(sysctl -n vm.loadavg)"
done
