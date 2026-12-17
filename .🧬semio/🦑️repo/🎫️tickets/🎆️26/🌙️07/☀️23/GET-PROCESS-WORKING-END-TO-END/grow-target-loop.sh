#!/bin/sh
# Retries `repo doctor --grow` for up to one hour; ends when the image grew.
here="$(cd "$(dirname "$0")" && pwd)"
cd "/Users/ueli/Documents/semio" || exit 1
log="$here/🗑️generated/grow-target.log"
end=$(( $(date +%s) + 3600 ))
while [ "$(date +%s)" -lt "$end" ]; do
  echo "== $(date -u +%FT%TZ)" >> "$log"
  repo --language=en doctor --grow >> "$log" 2>&1
  tail -n 20 "$log" | grep -q "grew by" && { echo "GROWN" >> "$log"; exit 0; }
  sleep 20
done
echo "TIMEOUT" >> "$log"
