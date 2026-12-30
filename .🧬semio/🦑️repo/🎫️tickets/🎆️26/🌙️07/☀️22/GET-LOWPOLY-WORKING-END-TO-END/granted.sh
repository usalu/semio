#!/bin/sh
# 🎟️ Runs one command under a memory grant of the host's capacity gate, asks again while the gate refuses, and ends the launcher when it still hangs 20 s after its command has finished. Usage: granted.sh <megabytes> <command...>
megabytes=$1; shift; tries=0; mark=$(mktemp); ended=$mark.end
stop() { for child in $(pgrep -P "$1"); do stop "$child"; done; kill -TERM "$1" 2>/dev/null; }
while :; do
  tries=$((tries + 1)); rm -f "$mark" "$ended"
  SEMIO_LANGUAGE=en repo capacity run --memory="$megabytes" -- sh -c 'mark=$1; shift; : > "$mark"; "$@"; code=$?; echo $code > "$mark.end"; exit $code' granted "$mark" "$@" & launcher=$!
  trap 'stop $launcher; exit 143' TERM INT HUP
  waited=0
  while kill -0 $launcher 2>/dev/null; do
    sleep 1
    if [ -f "$ended" ]; then waited=$((waited + 1)); [ $waited -ge 20 ] && { echo "the capacity launcher hung after its command ended; stopping it"; stop $launcher; break; }; fi
  done
  wait $launcher; code=$?
  [ -f "$ended" ] && code=$(cat "$ended")
  [ -f "$mark" ] && { rm -f "$mark" "$ended"; exit "$code"; }
  echo "not granted (attempt $tries) $(date +%T)"; [ $tries -ge 40 ] && exit 75; sleep 10
done
