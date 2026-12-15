#!/bin/sh
# usage: sample-playground-rss.sh LOG OUT
# Samples every second: RSS (MB) of the playground root process (the bun running "script.ts dev playground"), of each descendant
# (a stage child, vite, cargo ...) and of the whole tree, next to the last "[script]" stage line of LOG.
LOG="$1"; OUT="$2"
while :; do
  ts=$(date +%H:%M:%S)
  stage=$(grep -o '"command":"[^"]*","stage":"[^"]*"' "$LOG" 2>/dev/null | tail -1)
  ps -axo pid=,ppid=,rss=,command= | awk -v ts="$ts" -v stage="$stage" '
    { pid=$1; ppid[pid]=$2; rss[pid]=$3; cmd=$0; sub(/^ *[0-9]+ +[0-9]+ +[0-9]+ +/,"",cmd); command[pid]=cmd; n++; ids[n]=pid }
    END {
      for (i=1;i<=n;i++) { p=ids[i]; if (command[p] ~ /script\.ts dev playground/ && command[ppid[p]] !~ /script\.ts dev playground/ && command[p] !~ /awk|grep|sample/) roots[p]=1 }
      for (r in roots) {
        tree=rss[r]; line=sprintf("root %s:%dMB", r, rss[r]/1024)
        changed=1; mark[r]=1
        while (changed) { changed=0; for (i=1;i<=n;i++) { p=ids[i]; if (!(p in mark) && (ppid[p] in mark)) { mark[p]=1; changed=1; tree+=rss[p]; if (rss[p]>51200) { c=command[p]; k="other"; if (c ~ /stages\/.*script\.ts/) k="stage"; else if (c ~ /vite/) k="vite"; else if (c ~ /cargo/) k="cargo"; else if (c ~ /script\.ts dev playground/) k="worker"; line=line sprintf(" %s:%s:%dMB", k, p, rss[p]/1024) } } } }
        printf "%s | %s | tree %dMB | %s\n", ts, line, tree/1024, stage
      }
    }' >> "$OUT"
  sleep 1
done
