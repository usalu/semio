#!/usr/bin/env bash
# Full EN 1992 editor integration run directly; retries on repo tooling internal errors and warden kills.
set -u
T="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$T/../../../../../../.." && pwd)"
cd "$ROOT"
mkdir -p "$T/🗑️generated"
for attempt in $(seq 1 10); do
  while [ -e "$T/🗑️generated/HOLD-HEAVY" ]; do sleep 30; done
  LOG="$T/🗑️generated/en1992-direct-d$attempt.log"
  SEMIO_OFFLOAD=distribute SEMIO_COMPILER_PARALLELISM=1 repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-norm-en1992-editor --test integration -- --nocapture > "$LOG" 2>&1 < /dev/null
  if grep -a -q "^test result" "$LOG"; then break; fi
  if grep -a -q -E "Internal error|SIGKILL|memory warden|without a capacity grant|older format" "$LOG"; then sleep 300; continue; fi
  break
done
echo "$LOG" > "$T/🗑️generated/en1992-direct.done"
