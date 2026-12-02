#!/bin/zsh
# Stopgap until H434 lands: restart the fleet cache server child (child of the `cache` supervisor) when its physical footprint (incl. swapped/compressed) passes 3 GB.
LIMIT_MB=3072
for i in {1..2880}; do
  for sup in $(ps -axo pid=,ppid=,command= | awk '$2==1 && / cache$/ {print $1}'); do
    for c in $(ps -axo pid=,ppid= | awk -v p=$sup '$2==p{print $1}'); do
      line=$(footprint -p $c 2>/dev/null | awk '/phys_footprint:/{print $2, $3; exit}')
      mb=$(echo "$line" | awk '{v=$1; u=$2; if(u=="GB")v*=1024; else if(u=="KB")v/=1024; printf "%d", v}')
      [[ -n $mb && $mb -gt $LIMIT_MB ]] && ps -o command= -p $c | grep -q " cache$" && kill -KILL $c && echo "$(date +%T) restarted cache child $c at ${mb} MB footprint"
    done
  done
  sleep 30
done
