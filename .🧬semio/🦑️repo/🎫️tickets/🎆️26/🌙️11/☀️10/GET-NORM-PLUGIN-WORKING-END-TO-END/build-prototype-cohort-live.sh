#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
cd "$root" || exit 1
mkdir -p "$ticket/🗑️generated"
SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_COMPILER_PARALLELISM=1 NATIVE_EXEC_TARGET=workspace:components SEMIO_BUILD_MODE=prototype \
 repo capacity run --memory=4096 --cpu=1 -- repo "$ticket/native-exec.ts" "$root" ./📜️script.ts components describe norm norm-energy norm-eurocode norm-eurocode-materials norm-eurocode-structural --profile prototype --facet browser --minimum-lane-free $((8*1024**3)) > "$ticket/prototype-live-build.log" 2>&1
echo "prototype-live-build exit=$? at $(date +%T)" >> "$ticket/integration-verdicts.txt"
