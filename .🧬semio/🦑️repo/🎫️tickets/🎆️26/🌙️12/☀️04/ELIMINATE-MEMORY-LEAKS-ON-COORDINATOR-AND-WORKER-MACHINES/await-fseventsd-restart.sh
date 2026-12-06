#!/bin/sh
# 🔄️ Waits up to $1 minutes for the coordinator's fseventsd to get a new pid (a root restart), then samples its footprint, Spotlight and swap every minute for $2 minutes, to show the memory came back and stays down.
old=$(pgrep -x fseventsd | head -1); i=0
while [ $i -lt "${1:-480}" ] && [ "$(pgrep -x fseventsd | head -1)" = "$old" ]; do sleep 60; i=$((i+1)); done
[ "$(pgrep -x fseventsd | head -1)" = "$old" ] && { echo "fseventsd $old not restarted by $(date +%T)"; exit 0; }
echo "fseventsd restarted at $(date +%T)"; n=0
while [ $n -lt "${2:-30}" ]; do echo "$(date +%T) $(/usr/bin/top -l 1 -o mem -n 40 -stats pid,mem,command 2>/dev/null | grep -E ' (fseventsd|mds_stores) ' | tr -s ' ' | tr '\n' ' ') swap $(sysctl -n vm.swapusage | awk '{print $6}')"; n=$((n+1)); sleep 60; done
exit 0
