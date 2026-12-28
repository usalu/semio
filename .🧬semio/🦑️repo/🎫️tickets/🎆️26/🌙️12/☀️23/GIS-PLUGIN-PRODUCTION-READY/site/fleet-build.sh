#!/bin/sh
# 🚚️ Builds packages of one workspace for the browser on a free fleet machine and returns the .wasm files; each attempt starts right after a new replica cut, because a cut is valid for 30 s only. Usage: fleet-build.sh <workspace folder> <package,…> <prototype|release> <log name> [minutes]
here="$(cd "$(dirname "$0")" && pwd)"; cd "$here/../../../../../../../.." || exit 1
export SEMIO_LANGUAGE=en
out="$here/../🗑️generated/site"; log="$out/fleet-$4.log"
cut=.cache/f/replica-cut.json
end=$(( $(date +%s) + ${5:-60} * 60 )); seen="$(stat -f %m "$cut" 2>/dev/null)"; attempts=0
while [ "$(date +%s)" -lt "$end" ]; do
  now="$(stat -f %m "$cut" 2>/dev/null)"
  if [ "$now" = "$seen" ]; then sleep 2; continue; fi
  seen="$now"; attempts=$((attempts + 1))
  repo fleet run cargo build --on=any --seconds=3000 --configuration="$3" --target=wasm32-wasip2 --packages="$2" --output="$out/fleet-$4" -- "$1" > "$log" 2>&1
  code=$?
  if ! grep -qE '"code": "unavailable"|no worker could take|no live replica cut' "$log"; then echo "$4 exit $code after $attempts attempts"; exit "$code"; fi
done
echo "$4: not started after $attempts attempts"; exit 75
