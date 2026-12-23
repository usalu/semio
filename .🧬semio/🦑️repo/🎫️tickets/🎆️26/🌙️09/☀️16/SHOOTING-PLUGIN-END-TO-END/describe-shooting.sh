#!/bin/sh
# 🖨️ Compiles the Shooting component and refreshes its descriptor, which the playground requires. Waits while a crate that some manifest names is missing, and runs again when a colleague's edit or the memory queue stopped it. Usage: describe-shooting.sh [memory in MB]
T="$(cd "$(dirname "$0")" && pwd)"
cd "$T/../../../../../../.." || exit 1
L="$T/🗑️generated/describe-shooting.log"
n=1
while [ $n -le 20 ]; do
  until python3 "$T/dangling-crates.py" > /dev/null; do sleep 45; done
  repo --language=en capacity run --memory="${1:-480}" -- repo --language=en ./📜️script.ts components describe shooting --profile prototype > "$L" 2>&1
  code=$?
  echo "$(date +%T) run $n exit $code"
  [ $code -eq 0 ] && exit 0
  [ $code -eq 143 ] || grep -qaE "manifest does not exist|could give out only|admission-tempfail|changed (during|since)|manifests changed after|No such file" "$L" || break
  n=$((n + 1)); sleep 30
done
grep -aE -A8 "^error(\[E|:)|^[A-Za-z]*(Error|Refused): " "$L" | cut -c1-300 | head -60
exit 1
