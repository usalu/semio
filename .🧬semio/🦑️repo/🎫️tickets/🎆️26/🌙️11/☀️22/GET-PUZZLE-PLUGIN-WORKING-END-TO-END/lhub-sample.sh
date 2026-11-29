#!/usr/bin/env bash
out="$1"
while :; do
 t=$(date +%H:%M:%S)
 ps -eo pid,ppid,rss,comm,args --no-headers 2>/dev/null | awk -v t="$t" '$3>400000 && ($0 ~ /semio_hub_puzzle|lreg-native\/t\/debug/ || $4 ~ /^(cc|ld|lld|collect2|mold|rust-lld|gcc|clang)$/){printf "%s pid=%s ppid=%s rssMB=%d %s %s\n",t,$1,$2,$3/1024,$4,substr($0,index($0,$5),90)}' >> "$out"
 sleep 1
done
