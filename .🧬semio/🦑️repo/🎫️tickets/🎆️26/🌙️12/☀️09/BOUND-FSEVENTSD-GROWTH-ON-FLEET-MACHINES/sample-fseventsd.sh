#!/bin/sh
# Samples fseventsd, mds and swap every 60 s: epoch pid rss_kb cpu swap_used
out="$1"
while :; do
  set -- $(ps -axo pid=,rss=,%cpu=,comm= | awk '/fseventsd$/{print $1,$2,$3}')
  sw=$(sysctl -n vm.swapusage | awk '{print $6}')
  echo "$(date +%s) $(date +%H:%M:%S) $1 $2 $3 $sw" >> "$out"
  sleep 60
done
