#!/bin/bash
# Temporary until lane DLK's fix is installed: when no rustc compiles and a growth hold waits >300 s, kill the waiting rustc wrapper so its cargo releases the shared build locks.
while true; do
  sleep 60
  [ "$(pgrep -x rustc | wc -l | tr -d ' ')" -gt 0 ] && continue
  for g in $(pgrep -f "hold-capacity-growth"); do
    s=$(ps -o etime= -p $g | awk -F: '{if(NF==3)print $1*3600+$2*60+$3; else print $1*60+$2}')
    [ -n "$s" ] && [ "$s" -gt 300 ] || continue
    w=$(ps -o ppid= -p $g | tr -d ' ')
    echo "$(date +%H:%M:%S) kill growth $g wrapper $w waited ${s}s"
    kill $w $g 2>/dev/null
  done
done
