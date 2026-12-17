#!/bin/bash
cd /home/deck/semio
out=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated/arev34"
i=0
for f in "$@"; do i=$((i+1)); echo "=== $f" >> "$out/tests.txt"; timeout 900 repo test-file "$f" > "$out/t$i.txt" 2>&1; echo "exit $?" >> "$out/tests.txt"; tail -8 "$out/t$i.txt" >> "$out/tests.txt"; done
echo ALLDONE >> "$out/tests.txt"
