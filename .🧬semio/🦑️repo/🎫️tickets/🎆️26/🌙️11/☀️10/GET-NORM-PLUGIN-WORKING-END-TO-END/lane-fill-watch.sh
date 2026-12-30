#!/bin/sh
# Samples the fill of one compiler lane image until it reaches the warn mark, disappears or its run ends; read-only.
# usage: sh lane-fill-watch.sh <lane> <run log> [warn percent]
lane=${1:?lane}; log=${2:?run log}; warn=${3:-80}
here=$(cd "$(dirname "$0")" && pwd); root=/Users/ueli/Documents/semio/.cache/b/r; mount=$root/m/u/l/$lane
out="$here/🗑️generated/lane-fill-$lane.tsv"; peak=0; idle=0
while :; do
  set -- $(df -k "$mount" 2>/dev/null | tail -1)
  case "$9" in *"$lane") ;; *) echo "lane $lane is not mounted, peak ${peak} KiB"; exit 0;; esac
  [ "$3" -le "$peak" ] || peak=$3
  step=$(grep -E '^ +(Compiling|Running|Finished)|^running ' "$log" 2>/dev/null | tail -1 | sed 's/^ *//' | cut -c1-90)
  printf '%s\t%s\t%s\t%s\n' "$(date +%T)" "$3" "$peak" "$step" >> "$out"
  if [ $((peak * 100)) -ge $(($2 * warn)) ]; then echo "WARN $lane at $((peak * 100 / $2))%: $peak of $2 KiB, step: $step"; exit 0; fi
  if ps -axo command= | grep -q '[e]n1996/Cargo.toml'; then idle=0; else idle=$((idle + 1)); fi
  [ "$idle" -lt 4 ] || { echo "run ended, lane $lane peak $peak of $2 KiB, step: $step"; exit 0; }
  sleep 15
done
