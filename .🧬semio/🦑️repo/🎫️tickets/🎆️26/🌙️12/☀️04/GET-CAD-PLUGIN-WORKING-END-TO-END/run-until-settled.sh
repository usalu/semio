#!/usr/bin/env bash
# 🔂️ Reruns the native CAD tests while the compile errors change between runs (a teammate's batch landed mid-build); stops at a test verdict or when the same errors repeat.
# Usage: run-until-settled.sh <log prefix>
set -u
here="$(cd "$(dirname "$0")" && pwd)"; prefix="$1"; previous=""
export SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}"
for round in 1 2 3 4 5 6 7 8; do
  log="$prefix.$round.log"
  sh "$here/native-cad-tests.sh" > "$log" 2>&1 & pid=$!
  bash "$here/keep-run-prioritised.sh" "$pid" > "$prefix.$round.priority.log" 2>&1 &
  wait "$pid"; status=$?
  if grep -qE '^test result' "$log"; then echo "SETTLED tests ran, round $round, exit $status"; exit "$status"; fi
  errors="$(grep -E -A1 '^error(\[E[0-9]+\])?:' "$log" | grep -vE 'could not compile|^--' | sort -u)"
  echo "ROUND $round exit $status without tests; $(grep -c Compiling "$log") compiled"; echo "$errors" | head -8 | cut -c1-240
  if [ -n "$errors" ] && [ "$errors" = "$previous" ]; then echo "SETTLED same errors twice"; exit "$status"; fi
  previous="$errors"; sleep 20
done
echo "SETTLED round limit"; exit 1
