#!/bin/sh
# 🖨️ Compiles the Shooting component and refreshes its descriptor, which the playground requires; runs again while colleagues' files are still arriving.
T="$(cd "$(dirname "$0")" && pwd)"
cd "$T/../../../../../../.." || exit 1
L="$T/🗑️generated/describe-shooting.log"
n=1
while [ $n -le 12 ]; do
  python3 "$T/place-missing-sources.py" --apply | tail -1
  repo --language=en capacity run --memory=300 -- repo --language=en ./📜️script.ts components describe shooting --profile prototype > "$L" 2>&1
  code=$?
  echo "$(date +%T) run $n exit $code"
  [ $code -eq 0 ] && exit 0
  grep -qaE "manifest does not exist|unresolved-module|manifests changed after|Cannot find module|couldn't read|file not found for module|changed (during|since)|concurrent|admission-tempfail" "$L" || break
  n=$((n + 1)); sleep 60
done
grep -aE -A8 "^error(\[E|:)|^[A-Za-z]*(Error|Refused): " "$L" | cut -c1-400 | head -80
exit 1
