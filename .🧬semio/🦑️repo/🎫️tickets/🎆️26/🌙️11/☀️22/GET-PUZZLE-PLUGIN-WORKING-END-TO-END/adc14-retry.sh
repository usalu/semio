#!/usr/bin/env bash
T=$(cd "$(dirname "$0")" && pwd); G=$T/🗑️generated; start=$(date +%s)
while [ $(( $(date +%s) - start )) -lt 10800 ]; do
  "$T/adc14-test-ret.sh" "$G/adc14-flow-retry.log" 2400 --manifest-path /home/deck/semio/✏️s/🧑‍💻dev/🌊️flow/Cargo.toml >/dev/null 2>&1
  grep -q "test result" "$G/adc14-flow-retry.log" && { echo ran; exit 0; }
  sleep 1200
done
echo gave-up
