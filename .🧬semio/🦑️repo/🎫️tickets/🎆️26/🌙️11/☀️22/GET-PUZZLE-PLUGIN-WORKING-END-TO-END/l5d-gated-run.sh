#!/usr/bin/env bash
# usage: l5d-gated-run.sh <needMB> <grantMB> <log> <cargo args...>
need=$1; grant=$2; log=$3; shift 3
T="$(cd "$(dirname "$0")" && pwd)"
cd "$T/../../../../../../.."
if [ "$grant" -gt 4000 ]; then
  while true; do
    avail=$(awk '/MemAvailable/{print int($2/1024)}' /proc/meminfo)
    waiters=$(repo capacity status --json 2>/dev/null | python3 -c 'import json,sys; print(len(json.load(sys.stdin).get("waiters",[])))' 2>/dev/null || echo 99)
    [ "$avail" -ge "$need" ] && [ "$waiters" = 0 ] && break
    sleep 120
  done
fi
SEMIO_NATIVE_CARGO_JOBS=1 SEMIO_NATIVE_REFRESH_LOCK=1 SEMIO_NATIVE_LANE=5d repo capacity run --memory="$grant" -- timeout 14000 bash "$T/current-native-tests.sh" "🖐️5d" "$@" > "$log" 2>&1
echo "RC:$?" >> "$log"
