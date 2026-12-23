#!/bin/sh
# 🚦️ Gives the browser component build priority on build.lock: the other waiting builds are paused, old test programs and units are cleared under the lock, then only the component build may take it; the paused builds continue when it has ended. Usage (repo root): sh <this file> <component lockf pid> <paused lockf pid>…
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
component="$1"; shift
trap 'kill -CONT "$component" "$@" 2>/dev/null' EXIT
kill -STOP "$component" "$@"
/usr/bin/lockf -k "$ticket/🗑️generated/build.lock" sh -c '
  python3 -I "$1/🐍️drop-test-binaries.py" "$1/🗑️generated/b" 0
  python3 -I "$1/🐍️prune-superseded-units.py" "$1/🗑️generated/b" 5
  free=$(df -k "$1" | awk "NR==2 {print int(\$4/1048576)}")
  echo "free after pruning: $free GB"
  if [ "$free" -lt 12 ]; then rm -rf "$1/🗑️generated/b/debug"; df -h "$1" | tail -1; fi' sh "$ticket"
kill -CONT "$component"
while kill -0 "$component" 2>/dev/null; do sleep 15; done
echo "component build ended $(date)"
