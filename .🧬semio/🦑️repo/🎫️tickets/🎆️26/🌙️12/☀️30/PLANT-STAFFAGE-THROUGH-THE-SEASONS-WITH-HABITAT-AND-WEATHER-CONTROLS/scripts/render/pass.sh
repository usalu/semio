#!/bin/bash
# 🏁️ Central pass: pass.sh <letters> <check|no-check> <asset…>. One plant after the other in a fresh low-memory process, only while the kernel reports normal memory pressure; a plant that was stopped is tried again, at most sixty times (an orderly restart for memory does not count); without a verdict the old findings are replaced by NOT JUDGED; finished tiles are kept.
here="$(cd "$(dirname "$0")" && pwd)"; out="${PROOF_OUT:-$here/../../🗑️generated/proof}"; letters="$1"; mode="$2"; shift 2; [ "$mode" = check ] && mode=""
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); cd /Users/ueli/Documents/semio || exit 1
for a in "$@"; do
  try=0; steps=0; judged=0
  while [ "$try" -lt 60 ] && [ "$steps" -lt 2000 ]; do
    until [ "$(sysctl -n kern.memorystatus_vm_pressure_level)" -eq 1 ]; do sleep 3; done
    "$BUN" --smol "$here/proof.ts" "$a" "$out" "$letters" $mode 2>&1 | tail -3 | cut -c1-500 > "$out/$a.last"; code=${PIPESTATUS[0]}
    if [ "$code" -eq 0 ]; then judged=1; cat "$out/$a.last"; break; fi
    [ "$code" -eq 10 ] && { steps=$((steps + 1)); continue; }
    try=$((try + 1)); [ "$code" -ge 128 ] && { sleep 6; continue; }
    echo "$a stopped or failed with $code (try $try): $(head -c 300 "$out/$a.last")"; break
  done
  [ "$judged" -eq 1 ] || { echo "$a NOT JUDGED: the proof did not finish" | tee "$out/$a.txt"; }
done
echo "pass finished"
