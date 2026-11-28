#!/usr/bin/env bash
# Samples the resident memory of the Energy model compilers every 15 s until the energy queue ends.
G="$(cd "$(dirname "$0")" && pwd)/🗑️generated"
while pgrep -f "native-queue.sh energy" >/dev/null; do
  ps -axo rss=,args= | awk -v now="$(date +%H:%M:%S)" '/rustc --crate-name semio_s_artifact_energy_model_(snapshot|mutations|initialization) / && !/awk/ {match($0,/crate-name [a-z_]+/); printf "%s %d MB %s\n", now, $1/1024, substr($0,RSTART+11,RLENGTH-11)}' >> "$G/energy-rss.log"
  sleep 15
done
