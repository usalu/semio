#!/bin/bash
# 🏁️ Central pass: pass.sh <letters> <check|no-check> <asset…>. One plant after the other in a fresh low-memory process, only while the kernel reports normal memory pressure; a plant that was stopped is tried again, at most sixty times; finished tiles are kept.
here="$(cd "$(dirname "$0")" && pwd)"; out="$here/../../🗑️generated/proof"; letters="$1"; mode="$2"; shift 2; [ "$mode" = check ] && mode=""
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); cd /Users/ueli/Documents/semio || exit 1
for a in "$@"; do
  for try in $(seq 1 60); do
    until [ "$(sysctl -n kern.memorystatus_vm_pressure_level)" -eq 1 ]; do sleep 3; done
    "$BUN" --smol "$here/proof.ts" "$a" "$out" "$letters" $mode 2>&1 | tail -3 | cut -c1-500 > "$out/$a.last"; code=${PIPESTATUS[0]}
    if [ "$code" -eq 0 ]; then cat "$out/$a.last"; break; fi
    [ "$code" -eq 10 ] && continue
    [ "$code" -ge 128 ] && { sleep 6; continue; }
    echo "$a stopped or failed with $code (try $try): $(head -c 300 "$out/$a.last")"; break
  done
done
echo "pass finished"
