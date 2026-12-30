#!/bin/zsh
# 🕊️ Holds a running overlays-two-lanes.ts (started with the older limit of 80) still while the load is above 70; only processes of that run, always set going again at the end.
top=$(pgrep -f "bun overlays-two-lanes.ts run" | tail -1); held=0
tree() { local p=$1; print $p; for c in $(pgrep -P $p); do tree $c; done }
go() { for p in $(tree $top); do kill -CONT $p 2>/dev/null; done; held=0; }
trap 'go; exit 0' INT TERM EXIT
while kill -0 $top 2>/dev/null; do
 l=$(sysctl -n vm.loadavg | awk '{print int($2)}')
 if (( l > 70 && ! held )); then for p in $(tree $top); do kill -STOP $p 2>/dev/null; done; held=1; date "+%H:%M:%S held, load $l"; elif (( l <= 70 && held )); then go; date "+%H:%M:%S goes on, load $l"; fi
 sleep 10
done
