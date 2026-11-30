#!/usr/bin/env bash
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
for i in 1 2 3 4 5 6; do
  SEMIO_NATIVE_REFRESH_LOCK=1 SEMIO_NATIVE_CARGO_JOBS=1 LREG_BASE="$G/lreg-native" repo capacity run --memory=3500 -- timeout 14400 bash "$T/lreg-native.sh" 🌎️hub -Z profile-rustflags --config 'profile.test.package."semio-s-artifact-puzzle-5d-tests".rustflags=["-Zno-parallel-backend"]' -p semio-hub-puzzle --lib --no-fail-fast > "$G/coord-hub-u4.log" 2>&1; rc=$?
  echo "RC:$rc" >> "$G/coord-hub-u4.log"
  echo "$(date +%H:%M) hub u4 try $i rc=$rc $(grep -aE '^test result|error: could not|SIGTERM' "$G/coord-hub-u4.log"|tail -n2|tr '\n' ' '|cut -c1-260)" >> "$G/coord-hub-summary.txt"
  grep -aq '^test result' "$G/coord-hub-u4.log" && exit 0
  sleep 240
done
exit 1
