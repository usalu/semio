#!/bin/sh
# 👀️ Usage: watch-builds.sh [minutes]; ends at the first compile error, vanished build folder or finished run in a GIS build log written after the start, and prints it.
cd "$(dirname "$0")/.." || exit 1
mark="$(mktemp)"; end=$(( $(date +%s) + ${1:-55} * 60 ))
while [ "$(date +%s)" -lt "$end" ]; do
  for log in gismap/*generated/*.log gisterrain/*generated/*.txt shared/*generated/ws-*.log; do
    [ "$log" -nt "$mark" ] || continue
    case "$log" in *renderer-check*) grep -qaE "^First failure|^    Finished " "$log" || continue ;; esac
    grep -qaE '^error(\[|:)|^stage cargo (passed|failed)|^    Finished ' "$log" || continue
    echo "$log: $(grep -acE '^ *(Compiling|Checking)' "$log") crates, $(grep -acE '^error' "$log") errors"
    grep -aE '^test result' "$log" | sort | uniq -c | head -20
    grep -aE -A7 '^error' "$log" | head -80 | cut -c1-260
    rm -f "$mark"; exit 0
  done
  sleep 15
done
rm -f "$mark"; echo "no result within the time"
