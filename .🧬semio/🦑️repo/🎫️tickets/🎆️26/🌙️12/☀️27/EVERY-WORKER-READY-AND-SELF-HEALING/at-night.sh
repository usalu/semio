#!/bin/sh
# 🌙️ at-night.sh <dd.mm.yyyy HH:MM> <command>…: starts the command at that time, for work on the hub that is not urgent
T=$(date -j -f "%d.%m.%Y %H:%M" "$1" +%s) || exit 2; shift
while [ "$(date +%s)" -lt "$T" ]; do sleep 60; done
echo "$(date +%T) starts: $1 $2"
exec "$@"
