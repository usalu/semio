#!/bin/bash
# usage: peak-rss.sh <pattern> <out-file>: samples every 2 s the resident MB of each process whose command line contains <pattern>; keeps the maximum per pid and the maximum of the sum, until <out-file>.stop exists
declare -A top
sum_max=0
while [ ! -e "$2.stop" ]; do
  total=0
  while read -r pid rss cmd; do
    mb=$((rss / 1024)); total=$((total + mb))
    [ "$mb" -gt "${top[$pid]:-0}" ] && top[$pid]="$mb"
    names[$pid]="${cmd:0:60}"
  done < <(ps -axo pid=,rss=,command= | grep -F -- "$1" | grep -v "grep\|peak-rss")
  [ "$total" -gt "$sum_max" ] && sum_max=$total
  { echo "sum $sum_max"; for p in "${!top[@]}"; do echo "${top[$p]} $p ${names[$p]}"; done | sort -rn | head -6; } > "$2"
  sleep 2
done
