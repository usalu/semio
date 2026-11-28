#!/bin/sh
# 🔭️ Samples the largest rustc processes and the swap every 3 s while a viewer-fixes wasm build runs.
while pgrep -f viewer-fixes-wasm >/dev/null; do
  echo "$(date +%T) $(sysctl -n vm.swapusage | cut -c1-70)"
  ps -eo pid,rss,etime,command | grep "[r]ustc --crate-name" | sort -k2 -n -r | head -2 | awk '{printf "  %s %dMB %s %s %s\n", $1, $2/1024, $3, $5, $6}'
  sleep 3
done
