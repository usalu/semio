#!/usr/bin/env bash
crate="$1"; out="$2"; max=0
while true; do
  for pid in $(pgrep -f "bin/rustc --crate-name $crate "); do
    h=$(awk '/VmHWM/{print $2}' /proc/$pid/status 2>/dev/null); [ -z "$h" ] && continue
    [ "$h" -gt "$max" ] && { max=$h; echo "$(date +%T) rustc VmHWM ${h} kB" >> "$out"; }
  done
  sleep 1
done
