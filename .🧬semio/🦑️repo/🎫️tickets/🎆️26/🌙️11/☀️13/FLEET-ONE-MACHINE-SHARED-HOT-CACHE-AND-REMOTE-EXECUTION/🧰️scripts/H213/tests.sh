#!/bin/zsh
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127/🗑️generated/H213"
i=0; while read f; do i=$((i+1)); SEMIO_TEST_FILE_OFFLOAD=never repo test-file "$f" > "$G/t$i.out" 2>&1; echo "$i $? $f" >> "$G/tests.status"; done < "$G/list.txt"
echo done >> "$G/tests.status"
