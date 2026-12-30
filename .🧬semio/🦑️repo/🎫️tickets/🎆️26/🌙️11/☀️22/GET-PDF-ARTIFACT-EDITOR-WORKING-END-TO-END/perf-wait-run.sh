#!/bin/sh
# 🚦️ Runs perf-profile.ts once no other headless browser or sweep has run for 15 seconds and more than 45 percent memory is free.
ticket=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); cd "$ticket/../../../../../../.."
export SEMIO_REPO_SELF_REINSTALL=off PDF_PANE_URL="${PDF_PANE_URL:-http://127.0.0.1:6261/}" PDF_JOURNEY_OUT="${1:-perf-first}"
idle=0
while [ "$idle" -lt 15 ]; do
  free=$(memory_pressure | awk '/free percentage/{print $NF+0}')
  if pgrep -f 'chrome-headless-shell|sweep-[a-z-]*|pdf-[a-z-]*journey\.ts' >/dev/null || [ "$free" -le 45 ]; then idle=0; else idle=$((idle + 1)); fi
  sleep 1
done
echo "start $(date)"; exec repo "$ticket/perf-profile.ts"
