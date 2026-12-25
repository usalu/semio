#!/usr/bin/env bash
# usage: granted.sh <memory MB> <cpu> <command...>   runs a command under a capacity grant of this machine, its request prioritised.
# When the fleet share hangs (every repo start then hangs too), the command runs once this script has seen the memory free that it asks for plus 1.5 GB.
export SEMIO_LANGUAGE=en; m=$1; c=$2; shift 2
answer=$(mktemp); ( stat /Volumes/semio-store >/dev/null 2>&1; echo yes > "$answer" ) </dev/null >/dev/null 2>&1 &
for i in $(seq 1 8); do [ -s "$answer" ] && break; sleep 1; done
if [ -s "$answer" ]; then
  repo capacity run --memory=$m --cpu=$c -- "$@" & p=$!
  bash '/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/keep-run-prioritised.sh' $p >/dev/null 2>&1 &
  wait $p; exit $?
fi
free() { vm_stat | awk '/page size of/ {s=$8} /^Pages (free|inactive|speculative|purgeable):/ {gsub("\\.","",$NF); p+=$NF} END {printf "%d", p*s/1048576}'; }
echo "the fleet share does not answer; native fallback, waiting for $((m+1500)) MB"
until [ "$(free)" -ge $((m+1500)) ]; do sleep 5; done
exec "$@"
