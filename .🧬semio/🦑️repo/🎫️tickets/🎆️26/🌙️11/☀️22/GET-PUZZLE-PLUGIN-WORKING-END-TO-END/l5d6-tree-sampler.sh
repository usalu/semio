#!/usr/bin/env bash
crate="$1"; out="$2"; max=0
while true; do
  pid=$(pgrep -f "rustc --crate-name $crate " | head -1)
  if [ -n "$pid" ]; then
    all="$pid"; frontier="$pid"
    while [ -n "$frontier" ]; do
      next=$(for f in $frontier; do pgrep -P "$f"; done | tr '\n' ' '); all="$all $next"; frontier="$next"
    done
    sum=0; top=""; topv=0
    for p in $all; do
      v=$(awk '/VmRSS/{print $2}' /proc/$p/status 2>/dev/null); [ -z "$v" ] && continue
      sum=$((sum+v)); [ "$v" -gt "$topv" ] && { topv=$v; top=$(tr '\0' ' ' </proc/$p/cmdline | cut -c1-60); }
    done
    if [ "$sum" -gt "$max" ]; then max=$sum; echo "$(date +%T) tree ${sum} kB; largest ${topv} kB $top" >> "$out"; fi
  fi
  sleep 1
done
