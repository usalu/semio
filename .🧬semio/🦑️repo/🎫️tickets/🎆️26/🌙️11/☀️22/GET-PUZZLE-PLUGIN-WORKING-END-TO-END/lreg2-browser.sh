#!/usr/bin/env bash
cd /home/deck/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END"
L="$T/🗑️generated/lreg2-browser"; mkdir -p "$L"
for spec in "puzzle-2d-rs:test-browser-time-travel" "puzzle-3d-rs:test-browser-lifecycle" "puzzle-3d-rs:test-browser-wgpu-clipboard"; do
 n="${spec#*:}"; s=$(date +%s)
 repo capacity run --memory=2500 -- timeout 2400 repo run "@semio-tech/$spec" --exclude-dependencies --lang=en > "$L/$n.log" 2>&1
 echo "$n exit=$? secs=$(( $(date +%s)-s ))" >> "$L/summary.txt"
done
