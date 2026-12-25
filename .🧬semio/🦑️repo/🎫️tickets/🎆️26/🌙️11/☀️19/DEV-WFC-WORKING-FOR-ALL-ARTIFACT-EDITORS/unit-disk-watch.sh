#!/usr/bin/env bash
# 💽️ Runs the unit cache retirement (entries idle for 40 minutes) whenever less than 20 GiB (19 asked for plus a margin of one minute of writing) are free; prints one line per run.
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off
T="$(cd "$(dirname "$0")" && pwd)"; R=/Users/ueli/Documents/semio; end=$(($(date +%s)+${1:-28800}))
free(){ df -k /System/Volumes/Data | tail -1 | awk '{printf "%d", $4/1048576}'; }
while [ "$(date +%s)" -lt "$end" ]; do
  before=$(free)
  if [ "$before" -le 19 ]; then
    cd "$R" && repo tools exec --light bun -- "$T/unit-retire-once.ts" "$R/.cache/b/r/m/u" 100000 40 >/dev/null 2>&1
    echo "$(date +%H:%M) free ${before} GB -> $(free) GB"
    sleep 600
  fi
  sleep 60
done
