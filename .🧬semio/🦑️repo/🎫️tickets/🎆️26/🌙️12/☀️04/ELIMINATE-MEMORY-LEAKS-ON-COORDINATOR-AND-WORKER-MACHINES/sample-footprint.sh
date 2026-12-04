#!/bin/sh
# Samples phys_footprint of long-running repo processes and fseventsd every INTERVAL seconds.
out="$1"; interval="${2:-30}"
while true; do
  ts=$(date +%s)
  for p in $(pgrep -f 'semio/runtimes/bun|/b/t/m/bun|fseventsd'); do
    fp=$(footprint -p "$p" 2>/dev/null | awk '/phys_footprint:/{print $2$3; exit}')
    cmd=$(LC_ALL=en_US.UTF-8 ps -ww -o command= -p "$p" | sed -e 's#^[^ ]*bun ##' -e 's#/Users/ueli/Documents/semio/##g' | cut -c1-110 | tr '\n' ' ')
    echo "$ts $p $(ps -o rss= -p $p) $fp $cmd"
  done
  sleep "$interval"
done >> "$out"
