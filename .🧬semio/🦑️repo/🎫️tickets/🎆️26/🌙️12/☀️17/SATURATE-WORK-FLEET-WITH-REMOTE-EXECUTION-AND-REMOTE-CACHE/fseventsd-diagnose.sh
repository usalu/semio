#!/bin/sh
# Read-only evidence on a grown fseventsd. Run BEFORE restarting it: sudo sh fseventsd-diagnose.sh > fseventsd-$(hostname -s).txt 2>&1
p=$(pgrep -x fseventsd) || exit 1
echo "host=$(hostname -s) pid=$p at=$(date -u +%FT%TZ)"
ps -o etime=,rss=,time= -p "$p"
top -l 1 -stats pid,mem,cmprs,ports,th -pid "$p" | tail -2
vmmap -summary "$p"
heap -s "$p" | head -80
lsof -nP -p "$p" | head -200
sample "$p" 3 -mayDie
ls -lO /System/Volumes/Data/.fseventsd | head -20
du -sh /System/Volumes/Data/.fseventsd
mount
ps -axo pid,stat,etime,rss,command | awk '$2 ~ /T|Z/ || /fsmonitor|fseventsd|mds/' | cut -c1-200
