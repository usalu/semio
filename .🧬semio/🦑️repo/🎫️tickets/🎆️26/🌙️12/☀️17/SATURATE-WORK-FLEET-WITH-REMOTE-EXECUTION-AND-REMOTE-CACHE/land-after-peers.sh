#!/bin/sh
# 🚏️ Waits until no other `repo land` gate and no type check has run for two minutes, then lands: land-after-peers.sh <log-file> <repo land arguments>...
log=$1 quiet=0
shift
while [ "$quiet" -lt 8 ]; do
  if ps -axww -o command= | grep -v 'grep\|shell-snapshots\|land-after-peers' | grep -qE '(^|/)repo land (check |batch |verify |baseline|/|\.)|typescript/lib/tsc\.js'; then
    quiet=0
  else
    quiet=$((quiet + 1))
  fi
  sleep 15
done
echo "gates start $(date +%T), load$(uptime | sed 's/.*averages*://')"
repo land "$@" --language=en >"$log" 2>&1
code=$?
echo "land exit $code $(date +%T)"
grep -a -E '^([a-z-]+: (passed|FAILED)|Refused|Landed|Batch:|Rollback)|: [0-9]+ file\(s\), rollback|caused by this stage' "$log" | grep -av 'not caused' | cut -c1-600 | tail -30
exit $code
