#!/bin/sh
# 📈 Takes a fleet snapshot plus the coordinator's fseventsd and repo footprints every 5 min for $1 rounds.
cd "$(dirname "$0")" && mkdir -p 🗑️generated
i=0; while [ $i -lt "${1:-14}" ]; do
 python3 fleet-snapshot.py >/dev/null 2>&1
 printf '%s fseventsd_rss_mb=%s\n' "$(date +%H:%M)" "$(ps -o rss= -p "$(pgrep -x fseventsd)" | awk '{print int($1/1024)}')" >> 🗑️generated/coordinator.log
 i=$((i+1)); [ $i -lt "${1:-14}" ] && sleep 300
done
