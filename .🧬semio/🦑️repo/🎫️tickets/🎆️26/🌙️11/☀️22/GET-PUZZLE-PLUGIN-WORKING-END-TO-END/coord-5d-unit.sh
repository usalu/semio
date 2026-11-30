#!/usr/bin/env bash
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"; export SEMIO_NATIVE_LANE=5d SEMIO_NATIVE_CARGO_JOBS=1 SEMIO_NATIVE_REFRESH_LOCK=1
flags=(-Z profile-rustflags); for p in semio-s-artifact-puzzle-5d-testkit semio-s-artifact-puzzle-5d-tests semio-s-artifact-puzzle-5d-host-admission-tests semio-s-artifact-puzzle-5d-v1 semio-s-artifact-puzzle-5d; do flags+=(--config "profile.test.package.\"$p\".rustflags=[\"-Zno-parallel-backend\"]"); done
for i in 1 2 3 4; do
  repo capacity run --memory=3000 -- timeout 14400 bash "$T/current-native-tests.sh" 🖐️5d "${flags[@]}" --workspace --no-fail-fast > "$G/coord-5d-ws.log" 2>&1; rc=$?
  echo "RC:$rc" >> "$G/coord-5d-ws.log"
  echo "$(date +%H:%M) 5d-workspace try $i rc=$rc $(grep -aE '^error: could not compile' "$G/coord-5d-ws.log"|tail -2|tr '\n' ' '|cut -c1-200) $(grep -ac '^test result' "$G/coord-5d-ws.log") results" >> "$G/coord-5d-summary.txt"
  grep -aq 'SIGTERM' "$G/coord-5d-ws.log" || exit 0
  sleep 300
done
