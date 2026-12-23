#!/bin/sh
# 🧮️ Runs the pinned Cargo for the ticket builds, which build.lock already limits to one at a time. When less than 9 GB of disk are free it first deletes old test programs and superseded units (it runs under the build lock). Starts once 3.3 GB of memory are really free (below 4.5 GB with at most two jobs) and does not wait for reservations that idle services hold. While the component for the playground compiles, test builds use two jobs, so that both fit into memory. When the host's low-memory guard stops a build, it waits for free memory again and continues with the units already built, at most five times and then with one job. Usage (repo root): sh <this file> <cargo arguments>
attempt=0
tools="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
free_gigabytes() { df -k "$tools" | awk 'NR==2 {print int($4/1048576)}'; }
if [ "$(free_gigabytes)" -lt 9 ]; then
  python3 -I "$tools/🐍️drop-test-binaries.py" "$tools/🗑️generated/b" 0 >&2
  [ "$(free_gigabytes)" -lt 9 ] && python3 -I "$tools/🐍️prune-superseded-units.py" "$tools/🗑️generated/b" 30 >&2
fi
trap 'kill "$child" 2>/dev/null; exit 130' INT HUP
while :; do
  until [ "$(vm_stat | awk '/page size of/ {size=$8} /Pages (free|inactive|purgeable)/ {gsub("\\.", "", $NF); pages+=$NF} END {print int(pages*size/1048576)}')" -ge 3300 ]; do
    echo "native-cargo: waiting for 3.3 GB of free memory" >&2
    sleep 10
  done
  pgrep -f playground-component.sh > /dev/null && export CARGO_BUILD_JOBS=2
  [ "$(vm_stat | awk '/page size of/ {size=$8} /Pages (free|inactive|purgeable)/ {gsub("\\.", "", $NF); pages+=$NF} END {print int(pages*size/1048576)}')" -lt 4500 ] && [ "${CARGO_BUILD_JOBS:-4}" -gt 2 ] && export CARGO_BUILD_JOBS=2
  [ "$attempt" -gt 1 ] && export CARGO_BUILD_JOBS=1
  cargo "$@" &
  child=$!
  wait "$child"
  code=$?
  attempt=$((attempt + 1))
  case " $* " in *" --no-run "*) [ "$code" -eq 101 ] && [ -z "$repeated" ] && { repeated=1; echo "native-cargo: build failed, repeating once in case the low-memory guard ended a compiler process" >&2; continue; } ;; esac
  { [ "$code" -eq 143 ] && [ "$attempt" -le 5 ]; } || exit "$code"
  echo "native-cargo: stopped by the low-memory guard, continuing (attempt $attempt)" >&2
  sleep 20
done
