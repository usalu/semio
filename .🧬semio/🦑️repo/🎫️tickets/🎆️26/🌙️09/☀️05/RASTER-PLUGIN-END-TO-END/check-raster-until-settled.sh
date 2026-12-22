#!/usr/bin/env bash
cd "$(dirname "$0")/../../../../../../.." || exit 2
export PATH="$HOME/Library/Application Support/semio/fleet/entry/native:$PATH" SEMIO_LANGUAGE=en
out="$1"; shift
for attempt in $(seq 1 12); do
  "$@" > "$out.$attempt.txt" 2>&1; rc=$?
  real=$(grep -cE '^error(\[E[0-9]+\])?:' "$out.$attempt.txt")
  wrapped=$(grep -cE '^error: could not compile' "$out.$attempt.txt")
  refused=$(grep -c 'admission-tempfail' "$out.$attempt.txt")
  echo "attempt $attempt rc=$rc diagnostics=$((real - wrapped)) refused=$refused"
  [ $rc -eq 0 ] && exit 0
  [ $((real - wrapped)) -gt 0 ] && exit 1
  [ "$refused" -eq 0 ] && [ $rc -ne 75 ] && exit $rc
  sleep 20
done
exit 75
