#!/usr/bin/env bash
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; L="$T/🗑️generated/lbrowser-wasm-build.log"
for i in 1 2 3 4 5; do
  while [ -n "$(find 🧰️framework/🔨️modules/🌱️value 🧰️framework/🔨️modules/🎭️actor -name '*.rs' -not -path '*🧪️tests*' -mmin -12 -print -quit)" ]; do sleep 30; done
  repo capacity run --memory=2800 -- timeout 20000 bash "$T/lweb-browser-build-noinc.sh" > "$L" 2>&1; rc=$?
  echo "$(date +%H:%M) wasm try $i rc=$rc $(grep -aE '^error(\[|: could)' "$L" | sort -u | head -2 | tr '\n' ' ' | cut -c1-240)" >> "$T/🗑️generated/coord-wasm-summary.txt"
  [ $rc = 0 ] && exit 0
done
exit 1
