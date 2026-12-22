#!/usr/bin/env bash
set -u
ticket="$(cd "$(dirname "$0")" && pwd)"
cd "$(cd "$ticket/../../../../../../.." && pwd)" || exit 2
log="$ticket/🗑️generated/$1"; shift
mkdir -p "$ticket/🗑️generated"
status=3
for attempt in 1 2 3 4; do
  if ! repo cargo --store=shared --configuration=prototype -- update --workspace --offline >"$log.lock" 2>&1; then
    tail -n 1 "$log.lock"; sleep 120; continue
  fi
  SEMIO_TEST_ARTIFACT_DIR="$ticket/🗑️generated/a" repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --locked --offline "$@" >"$log" 2>&1
  status=$?
  grep -q 'cannot update the lock file\|Cargo ingress unavailable' "$log" || break
  tail -n 3 "$log"
done
echo "exit $status after $attempt attempt(s)"
exit $status
