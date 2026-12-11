#!/bin/sh
# Samples the loose-drain progress lines of the replica log with wall-clock stamps and the loose count every 5 minutes, for $1 minutes.
log=/Users/ueli/Library/Logs/semio-fleet-replica.log; out="$2"; end=$(( $(date +%s) + $1*60 )); next=0
tail -n0 -F "$log" | while IFS= read -r line; do case "$line" in *'"stage":"loose-drain"'*) echo "$(date +%H:%M:%S) $line" >> "$out";; esac; [ "$(date +%s)" -ge "$end" ] && break; if [ "$(date +%s)" -ge "$next" ]; then echo "$(date +%H:%M:%S) $(git -C /Users/ueli/Documents/semio count-objects -v 2>/dev/null | grep -E '^count' )" >> "$out"; next=$(( $(date +%s) + 300 )); fi; done
