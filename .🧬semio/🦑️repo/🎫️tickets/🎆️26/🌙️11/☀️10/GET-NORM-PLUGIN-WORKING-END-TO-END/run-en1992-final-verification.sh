#!/usr/bin/env bash
# Runs the EN 1992 schema oracle comparison, then the full editor integration suite; each step is retried on warden kills and tooling errors, and waits while HOLD-HEAVY exists.
set -u
T="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$T/../../../../../../.." && pwd)"
G="$T/🗑️generated"
cd "$ROOT"
mkdir -p "$G"
step() {
  local name="$1"; shift
  for attempt in $(seq 1 10); do
    while [ -e "$G/HOLD-HEAVY" ]; do sleep 30; done
    local log="$G/en1992-final-$name-$attempt.log"
    SEMIO_OFFLOAD=distribute SEMIO_COMPILER_PARALLELISM=1 repo cargo --store=shared --configuration=prototype --parallelism=1 -- "$@" > "$log" 2>&1 < /dev/null
    if grep -a -q "^test result" "$log"; then echo "$log" > "$G/en1992-final-$name.done"; return 0; fi
    if grep -a -q -E "Internal error|SIGKILL|memory warden|without a capacity grant|older format|waiting up to .* for the tree" "$log"; then sleep 300; continue; fi
    echo "$log" > "$G/en1992-final-$name.done"; return 1
  done
  echo "$log" > "$G/en1992-final-$name.done"; return 1
}
step schema test -p semio-s-artifact-norm-en1992-schema --lib -- --nocapture shear_checks_v05 independent_python_oracle
step editor test -p semio-s-artifact-norm-en1992-editor --test integration -- --nocapture
