#!/bin/bash
# 👀️ Waits until release.sh ends or the given seconds pass, then prints the build state. Usage: watch-release.sh [seconds]
cd "$(dirname "$0")" || exit 1; end=$((SECONDS+${1:-560}))
while [ $SECONDS -lt $end ] && pgrep -f 'second-build/release\.sh' > /dev/null; do sleep 10; done
pgrep -f 'second-build/release\.sh' > /dev/null && echo RUNNING || echo ENDED; cat 🗑️generated/release.out
log="$(ls -t 🗑️generated/*release*.log 🗑️generated/release-procedural.log 2>/dev/null | head -1)"; echo "$log"
grep -E 'unit\(s\) processed' "$log" | tail -1 | cut -c1-300; echo "artifacts $(grep -c '"compiler-artifact"' "$log")"
grep -vE '^\[script\]|^\[units\]|^\{|still waiting|^Waiting|warning|^ *(\||=|-->|[0-9]+ \|)' "$log" | grep -v '^$' | tail -4 | cut -c1-280
grep -cE '^error|": error' "$log"; df -h ~ | awk 'NR>1{print $4" free"}'; sysctl -n vm.swapusage
