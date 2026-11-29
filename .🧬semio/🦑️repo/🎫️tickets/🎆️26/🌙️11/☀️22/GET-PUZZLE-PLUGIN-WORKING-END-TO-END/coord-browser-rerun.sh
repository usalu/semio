#!/usr/bin/env bash
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; L="$T/🗑️generated/coord-browser"; mkdir -p "$L"
ready() { ! timeout 90 repo service host status --lang en 2>&1 | grep -q "No repo graph service"; }
for i in $(seq 1 40); do ready && break; sleep 120; done
ready || { echo "service-never-ready" >> "$L/summary.txt"; exit 1; }
for t in puzzle-2d-rs:test-browser-time-travel puzzle-3d-rs:test-browser-lifecycle puzzle-3d-rs:test-browser-wgpu-clipboard; do
  s=$(date +%s); repo capacity run --memory=2500 -- timeout 3000 repo run "@semio-tech/$t" --exclude-dependencies --lang=en > "$L/${t#*:}.log" 2>&1
  echo "$t exit=$? secs=$(( $(date +%s)-s ))" >> "$L/summary.txt"
done
