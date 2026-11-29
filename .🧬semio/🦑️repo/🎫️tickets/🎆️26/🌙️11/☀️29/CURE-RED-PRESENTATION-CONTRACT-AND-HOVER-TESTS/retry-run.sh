#!/usr/bin/env bash
# Usage: RUN_NAME=<n> retry-run.sh <unittest module>...   Re-runs run-mac.sh (up to 5 times) while the only error is another lane touching a UI source during the capture ("sources changed during handoff capture").
T="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
for attempt in $(seq 1 ${ATTEMPTS:-5}); do
  "$T/run-mac.sh" "$@" > "$T/🗑️generated/retry-${RUN_NAME:-x}.out" 2>&1; rc=$?
  grep -q "sources changed during handoff capture" "$T/🗑️generated/tests-${RUN_NAME:-shared}/last.log" || break
  echo "attempt $attempt hit the foreign source change, retrying"
done
tr '\r' '\n' < "$T/🗑️generated/retry-${RUN_NAME:-x}.out" | grep -E "^(OK|FAILED|AssertionError|RuntimeError|Ran )"; exit $rc
