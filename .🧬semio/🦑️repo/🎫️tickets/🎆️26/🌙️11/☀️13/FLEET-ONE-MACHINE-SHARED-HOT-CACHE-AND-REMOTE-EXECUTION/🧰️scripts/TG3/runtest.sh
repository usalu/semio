#!/bin/zsh
# usage: runtest.sh <overlay> <label> <rep> <relative test file...>
O=$1; lab=$2; rep=$3; shift 3
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
B=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
export SEMIO_TEST_PYTHON_BINARY=/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14
cd "$O" || exit 9
i=0
for f in "$@"; do i=$((i+1)); s=$(date +%s)
  W=$($B .tg3-envwire.ts) || exit 8
  eval "$(echo $W | python3 -c "import json,sys,shlex;d=json.load(sys.stdin);[print('export %s=%s'%(k,shlex.quote(v))) for k,v in d.items()]")" 
  export SEMIO_TEST_ARTIFACT_DIR="/Users/ueli/.l-H403/o/3f08/TG3art/$lab-$rep-$i"
  mkdir -p "$SEMIO_TEST_ARTIFACT_DIR"; $B test "./$f" --timeout 120000 > "$T/🗑️generated/TG3/$lab-$rep-$i.txt" 2>&1; rc=$?
  echo "$lab rep$rep file$i rc=$rc $(( $(date +%s)-s ))s" >> "$T/🗑️generated/TG3/summary.txt"
done
