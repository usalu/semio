#!/bin/bash
# ⏳️ Waits until release.sh ends, a new group finishes, or the seconds pass; prints the group lines and the state of the newest log. Usage: wait-group.sh <seconds>
cd "$(dirname "$0")" || exit 1; before="$(grep -cE '^(GROUP|ALL)' 🗑️generated/release.out)"; end=$((SECONDS+${1:-560}))
while [ $SECONDS -lt $end ] && pgrep -f 'second-build/release\.sh' > /dev/null && [ "$(grep -cE '^(GROUP|ALL)' 🗑️generated/release.out)" = "$before" ]; do sleep 10; done
pgrep -f 'second-build/release\.sh' > /dev/null && echo RUNNING || echo '!!! ENDED !!!'; tail -5 🗑️generated/release.out | cut -c1-200
log="$(ls -t 🗑️generated/release-procedural.log 🗑️generated/group-*-release.log 2>/dev/null | head -1)"; echo "$log"; grep 'unit(s) processed' "$log" | tail -1 | cut -c1-260; grep -E '^\[(admission|capacity)\]' "$log" | grep -v 'waits in the broker' | tail -2 | cut -c1-260; df -h ~ | awk 'NR>1{print $4" free"}'
