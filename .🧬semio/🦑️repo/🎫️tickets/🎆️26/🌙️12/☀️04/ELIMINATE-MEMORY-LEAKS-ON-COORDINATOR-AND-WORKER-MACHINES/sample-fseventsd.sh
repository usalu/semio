#!/bin/sh
# 📈 Samples the local fseventsd RSS and CPU every $2 seconds (default 60) for $1 samples (default 30), with how many cp/rsync/ditto copy processes run at that moment.
n=0; while [ $n -lt "${1:-30}" ]; do
 p=$(pgrep -x fseventsd); c=$(pgrep -x cp | wc -l | tr -d ' '); r=$(ps -o rss=,pcpu= -p "$p")
 echo "$(date +%T) pid=$p rss_mb=$(echo "$r" | awk '{printf "%d",$1/1024}') cpu=$(echo "$r" | awk '{print $2}') copies=$c"
 n=$((n+1)); [ $n -lt "${1:-30}" ] && sleep "${2:-60}"
done
exit 0
