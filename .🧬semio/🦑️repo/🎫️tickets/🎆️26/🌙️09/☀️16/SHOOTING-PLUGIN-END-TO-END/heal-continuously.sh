#!/bin/sh
# 🩹 Runs the healer over the crates of a manifest list every two minutes, so files that a colleague's machine did not publish arrive before a build needs them. Usage: heal-continuously.sh <manifest list> [minutes]
T="$(cd "$(dirname "$0")" && pwd)"
cd "$T/../../../../../../.." || exit 1
end=$(($(date +%s) + ${2:-600} * 60))
while [ "$(date +%s)" -lt "$end" ]; do
  python3 "$T/heal-missing-sources.py" --apply --quiet-minutes=1 "--crates=$1" | grep -E "^(PLACED|REFRESHED)" | sed "s/^/$(date +%T) /"
  sleep 120
done
