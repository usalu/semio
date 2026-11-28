#!/bin/zsh
# usage: retry-offload.sh <test-file> <out.json> <attempts>: offloads one file until a worker ran it
D="$(dirname "$0")"
for i in $(seq 1 "$3"); do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 nice -n 10 bun "$D/offload-one.ts" "$1" 1700 > "$2" 2>/dev/null
  grep -q '"kind": "ran"' "$2" && exit 0
  sleep 20
done
exit 1
