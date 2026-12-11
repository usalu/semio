#!/bin/sh
# Samples fseventsd every <interval> s: epoch time pid footprint compressed cpu threads swap_used (top MEM/CMPRS = phys footprint, counts compressed pages that ps rss misses).
out="$1"; every="${2:-60}"
while :; do
  p=$(pgrep -x fseventsd)
  row=$(top -l 1 -pid "$p" -stats pid,mem,cmprs,cpu,th | tail -1)
  sw=$(sysctl -n vm.swapusage | awk '{print $6}')
  echo "$(date +%s) $(date +%H:%M:%S) $row $sw" >> "$out"
  sleep "$every"
done
