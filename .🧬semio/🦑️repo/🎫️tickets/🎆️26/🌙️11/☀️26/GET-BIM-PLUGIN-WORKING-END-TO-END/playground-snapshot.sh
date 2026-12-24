#!/bin/sh
# usage: playground-snapshot.sh DIGEST LOG [BUILD_LOG]; serves the BIM editor from one captured source state, after BUILD_LOG reports a finished component
digest=${1:?snapshot digest} log=${2:?absolute log path} build=$3
cd /Users/ueli/Documents/semio || exit 1
while [ -n "$build" ] && ! grep -aq '\[snapshot-build\] attempt .* ended 0' "$build"; do
  pgrep -f 'snapshot-build[.]sh' >/dev/null || { sleep 5; grep -aq '\[snapshot-build\] attempt .* ended 0' "$build" || { echo "the component build ended without a component"; exit 1; }; }
  sleep 5
done
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD_FLEET_SLOTS=0 SEMIO_BUILD_MODE=prototype SEMIO_VITE_HMR=0
exec repo ./📜️script.ts dev playground bim react prototype --source-cut="$digest" >"$log" 2>&1
