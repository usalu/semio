#!/usr/bin/env bash
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; L="$T/🗑️generated/lreg2-hub"
for i in $(seq 1 10); do
  bash "$T/lreg2-hub.sh"
  grep -aq '^test result' "$L/hub.log" && exit 0
  grep -aE '^error(\[|:)' "$L/hub.log" | sort -u | head -3 | sed "s/^/try $i: /" >> "$L/retries.txt"
  sleep 180
done
exit 1
