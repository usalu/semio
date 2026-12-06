#!/usr/bin/env bash
# Runs an EN 1992 editor integration step, relaunching when the memory warden kills it.
set -u
T="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$T/../../../../../../.." && pwd)"
cd "$ROOT"
STEP="$1"; shift
mkdir -p "$T/🗑️generated"
for attempt in 1 2 3 4 5 6 7 8; do
  LOG="$T/🗑️generated/en1992-$STEP-$attempt.log"
  env SEMIO_OFFLOAD=never SEMIO_COMPILER_PARALLELISM=1 "$@" repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-norm-en1992-editor --test integration ${FILTER:-} -- --nocapture > "$LOG" 2>&1 < /dev/null
  if grep -a -q -E "SIGKILL|memory warden|waiting up to .* for the tree" "$LOG" && ! grep -a -q "^test result" "$LOG"; then sleep 60; continue; fi
  break
done
echo "$LOG"
grep -a -E "^test result|panicked at|FAILED" "$LOG" | cut -c1-300
