#!/bin/bash
set -u
worktree=/Users/ueli/Documents/semio
marker="$worktree/.cache/f/boot/rebaseline.json"
origin=/Volumes/semio-store/v1/origins/g1-m20
native="$HOME/Library/Application Support/semio/fleet/entry/native/repo"
log="$(cd "$(dirname "$0")" && pwd)/🗑️generated/watch-lift.log"
deadline=$(( $(date +%s) + ${1:-21600} ))
while [ "$(date +%s)" -lt "$deadline" ]; do
  now=$(date +%s)
  status=$(cd "$worktree" && timeout 60 "$native" replica status --language en 2>&1 | sed -n '3p;5p' | tr '\n' ' ')
  if [ -e "$marker" ]; then
    if [ -n "$(ls -A "$origin/segments" 2>/dev/null)" ] || [ -e "$origin/head.json" ]; then printf '%s ALARM published-before-lift %s\n' "$now" "$(ls -A "$origin" | tr '\n' ' ')" >>"$log"; exit 3; fi
    printf '%s marker %s\n' "$now" "$status" >>"$log"
  else
    printf '%s LIFTED %s origin=%s\n' "$now" "$status" "$(ls -A "$origin" 2>/dev/null | wc -l | tr -d ' ')" >>"$log"; exit 0
  fi
  sleep 30
done
printf '%s TIMEOUT\n' "$(date +%s)" >>"$log"; exit 2
