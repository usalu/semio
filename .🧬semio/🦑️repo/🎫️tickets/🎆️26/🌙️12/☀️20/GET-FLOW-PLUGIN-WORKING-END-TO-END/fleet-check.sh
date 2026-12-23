#!/bin/sh
# 🛰️ Checks one Cargo workspace on a fleet worker and keeps the log: fleet-check.sh <log-name> <worker|any> <workspace-folder>
here=$(cd "$(dirname "$0")" && pwd); cd /Users/ueli/Documents/semio || exit 2
logs="$here/🗑️generated/fleet"; mkdir -p "$logs"
repo fleet run --on="$2" --memory=6144 --seconds=3600 cargo check --lib --tests --configuration=prototype "$3" --language=en > "$logs/$1.log" 2>&1
code=$?; echo "EXIT $code $(date '+%H:%M:%S')" >> "$logs/$1.log"; tail -c 2500 "$logs/$1.log"; exit $code
