#!/bin/sh
# ⏳️ Returns once at least $1 assets outside the comma list $2 are ready for goofy, or after $3 seconds.
end=$(( $(date +%s) + ${3:-3300} ))
while [ "$(date +%s)" -lt "$end" ]; do
  t=$(python3 "$(dirname "$0")/ready.py" | sed -n 's/^ready [0-9]* *//p' | tr ' ' '\n' | cut -d: -f1 | grep -vxF "$(echo "${2:-none}" | tr ',' '\n')" | grep -c .)
  [ "$t" -ge "$1" ] && break
  sleep 20
done
python3 "$(dirname "$0")/ready.py"; memory_pressure | tail -1
