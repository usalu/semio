#!/bin/sh
# 🧺️ Every $2 s ($1 samples): per machine, its code-snapshot temporary directories in the store (all / younger than 10 min; the fixed replica keeps at most one young one per machine) and coordinator fseventsd RSS and CPU.
C=/Users/Shared/semio-store/v1/bootstrap/code; n=0
while [ $n -lt "${1:-12}" ]; do
 now=$(date +%s); p=$(pgrep -x fseventsd | head -1)
 echo "$(date +%T) fseventsd $(ps -o rss=,%cpu= -p $p | awk '{printf "%d MB %s%%", $1/1024, $2}') load $(sysctl -n vm.loadavg | awk '{print $2}')"
 ls -a $C | grep '^\.tmp-' | while read d; do echo "$(echo $d | sed -E 's/^\.tmp-([^-]+-[^-]+)-.*/\1/') $(( (now - $(stat -f %m $C/$d 2>/dev/null || echo $now)) / 60 ))"; done | awk '{t[$1]++; if($2<10)y[$1]++} END{for(k in t)printf " %s %d/%d", k, t[k], y[k]+0; print ""}'
 n=$((n+1)); [ $n -lt "${1:-12}" ] && sleep "${2:-300}"
done
exit 0
