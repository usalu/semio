#!/bin/sh
# 🎟️ Runs one native build under a memory grant of the host's capacity gate, so the memory warden knows it, and asks again while the gate refuses. Usage: granted.sh <megabytes> <command...>
megabytes=$1; shift; tries=0; mark=$(mktemp)
while :; do
  tries=$((tries + 1)); rm -f "$mark"
  SEMIO_LANGUAGE=en repo capacity run --memory="$megabytes" -- sh -c 'mark=$1; shift; : > "$mark"; exec "$@"' granted "$mark" "$@"; code=$?
  [ -f "$mark" ] && { rm -f "$mark"; exit $code; }
  echo "not granted (attempt $tries) $(date +%T)"; [ $tries -ge 20 ] && exit 75; sleep 10
done
