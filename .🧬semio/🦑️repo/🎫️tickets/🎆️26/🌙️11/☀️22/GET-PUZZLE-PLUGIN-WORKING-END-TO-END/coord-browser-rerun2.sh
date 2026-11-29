#!/usr/bin/env bash
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; L="$T/🗑️generated/coord-browser2"; mkdir -p "$L"
for t in puzzle-2d-rs:test-browser-time-travel puzzle-3d-rs:test-browser-lifecycle puzzle-3d-rs:test-browser-wgpu-clipboard; do
  s=$(date +%s); repo capacity run --memory=2500 -- timeout 10000 repo run "@semio-tech/$t" --lang=en > "$L/${t#*:}.log" 2>&1
  echo "$t exit=$? secs=$(( $(date +%s)-s ))" >> "$L/summary.txt"
done
