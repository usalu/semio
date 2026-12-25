#!/bin/sh
# 🚚️ Usage: fleet-check.sh <artifact folder name> <log name> [minutes]; checks one GIS artifact workspace on a fleet worker. A replica cut is valid for 30 s only, so each attempt starts right after a new cut appears; it retries while no worker is free.
cd "$(dirname "$0")/../../../../../../../.." || exit 1
export SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}"
log="$(ls -d .*semio/*repo/*tickets/*26/*12/*23/GIS-PLUGIN-PRODUCTION-READY/shared/*generated)/fleet-$2.log"
cut=.cache/f/replica-cut.json
end=$(( $(date +%s) + ${3:-60} * 60 )); seen="$(stat -f %m "$cut" 2>/dev/null)"; attempts=0
while [ "$(date +%s)" -lt "$end" ]; do
  now="$(stat -f %m "$cut" 2>/dev/null)"
  if [ "$now" = "$seen" ]; then sleep 2; continue; fi
  seen="$now"; attempts=$((attempts + 1))
  repo fleet run cargo check --on=any --seconds=3000 --configuration=prototype --lib -- "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/$1" > "$log" 2>&1
  code=$?
  if ! grep -qE '"code": "unavailable"|no worker could take|no live replica cut' "$log"; then
    echo "$2 exit $code after $attempts attempts"
    grep -aE '^error|"code"|"en"' "$log" | sort | uniq -c | sort -nr | head -30 | cut -c1-300
    tail -5 "$log" | cut -c1-300
    exit "$code"
  fi
  echo "attempt $attempts: $(grep -aoE 'no live replica cut|no worker could take the operation: .*' "$log" | head -1 | cut -c1-200)"
done
echo "$2: not started in time after $attempts attempts"; exit 75
