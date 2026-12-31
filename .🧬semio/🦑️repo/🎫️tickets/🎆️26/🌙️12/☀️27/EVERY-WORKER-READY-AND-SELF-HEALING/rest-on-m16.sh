#!/bin/sh
# 🛰️ Takes the files the long run on the hub has not reached yet from the end of its list and runs each on g1-m16; one that passes there is marked done, so the hub leaves it out. Everything else (failed, not taken, banned) stays with the hub. Usage: rest-on-m16.sh <scratch folder> <stage folder>
cd /Users/ueli/Documents/semio || exit 2
X="$1"; S="$2"; P="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/test-on-m16.py"
tail -r "$X/files.txt" > "$X/files-back.txt"
while IFS= read -r f; do grep -qxF "$f" "$X/done.txt" && continue
 o=$(python3 -I "$P" "$S" "$f" 2>&1 < /dev/null); e=$?; [ "$e" = 0 ] && printf '%s\n' "$f" >> "$X/done.txt"
 echo "m16 | exit $e | $(printf '%s\n' "$o" | grep -E 'PASSED|FAILED|not taken|NOTHING' | tail -1 | cut -c1-110) | $f"; printf '%s\n' "$o" | grep -E 'HAND-OVER|ATTENTION'; done < "$X/files-back.txt"
echo "end $(date +%T)"
