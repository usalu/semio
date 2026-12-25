#!/bin/sh
# 🖨️ Compiles the Shooting component and refreshes its descriptor, which the playground requires. Waits while a crate that some manifest names is missing, and runs again when a colleague's edit or the memory queue stopped it. Takes other machines' newest sources first only with UPDATE=1, because they force a wide recompile. Usage: describe-shooting.sh [memory in MB]
T="$(cd "$(dirname "$0")" && pwd)"
cd "$T/../../../../../../.." || exit 1
L="$T/🗑️generated/describe-shooting.log"
n=1
while [ $n -le 20 ]; do
  [ -n "$UPDATE" ] && python3 "$T/update-sources.py" --apply | tail -1
  grep -qa "unresolved-module" "$L" 2>/dev/null && python3 "$T/heal-missing-sources.py" --apply --quiet-minutes=3 | cut -d" " -f1 | sort | uniq -c
  while :; do
    python3 "$T/drop-identical-tables.py" | cut -c1-200
    python3 "$T/undeclared-inheritance.py" --apply | cut -c1-200
    python3 "$T/dangling-crates.py" > /dev/null && break
    python3 "$T/update-sources.py" --apply | tail -1
    python3 "$T/dangling-crates.py" > /dev/null && break
    sleep 30
  done
  repo --language=en capacity run --memory="${1:-480}" -- repo --language=en ./📜️script.ts components describe shooting --profile prototype > "$L" 2>&1
  code=$?
  echo "$(date +%T) run $n exit $code"
  [ $code -eq 0 ] && exit 0
  [ $code -eq 143 ] || grep -qaE "manifest does not exist|could give out only|admission-tempfail|changed (during|since)|manifests changed after|No such file|CargoLockRefused|duplicate key|TOML Parse error|unresolved-module|modified after Cargo started|waited too long for compiler admission|parent memory wait limit" "$L" || break
  n=$((n + 1)); sleep 30
done
grep -aE -A8 "^error(\[E|:)|^[A-Za-z]*(Error|Refused): " "$L" | cut -c1-300 | head -60
exit 1
