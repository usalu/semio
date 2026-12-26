#!/bin/sh
# 🚪️ While a landing waits in an open landing window for an automatic graph refresh (`repo show projects` started by the graph role), ends that read with INT; every other read is left alone: land-door-watch.sh <land-log> <land-task-output>
log=$1 output=$2
while ! grep -q 'land exit' "$output" 2>/dev/null; do
  if tail -n 2 "$log" | grep -q 'Waiting for pid'; then
    status=$(repo land status --language=en)
    holder=$(echo "$status" | sed -n 's/^Running reads: pid \([0-9]*\) .*show projects.*/\1/p')
    if [ -n "$holder" ] && echo "$status" | grep -q '^Fixed landing window open' && tail -n 2 "$log" | grep -q "Waiting for pid $holder " && ps eww -p "$holder" | grep -q 'SEMIO_GRAPH_BACKGROUND=1' && ps eww -p "$holder" | grep -q 'SEMIO_SIDECAR_CHILD=1'; then
      kill -INT "$holder" && echo "INT to graph refresh read $holder at $(date +%T)"
    fi
  fi
  sleep 5
done
