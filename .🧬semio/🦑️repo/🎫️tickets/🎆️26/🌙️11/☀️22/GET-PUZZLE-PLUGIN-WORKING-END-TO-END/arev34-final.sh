#!/bin/bash
cd /home/deck/semio
out=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated/arev34-final"; mkdir -p "$out"; : > "$out/summary.txt"
i=0
for f in "$@"; do i=$((i+1)); timeout 1500 repo test-file "$f" > "$out/f$i.txt" 2>&1; echo "$? $f" >> "$out/summary.txt"; grep -E "^  FAIL|^(passed|FAILED) " "$out/f$i.txt" | cut -c1-300 >> "$out/summary.txt"; done
echo ALLDONE >> "$out/summary.txt"
