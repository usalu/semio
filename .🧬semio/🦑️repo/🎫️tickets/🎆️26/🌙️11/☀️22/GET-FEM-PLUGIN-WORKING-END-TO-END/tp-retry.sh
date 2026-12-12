#!/bin/bash
# usage: tp-retry.sh <log> <tries> <cargo test args...>; retries on peer breakage / compiler crashes
log="$1"; tries="$2"; shift 2
here="$(cd "$(dirname "$0")" && pwd)"
for i in $(seq 1 "$tries"); do
  "$here/tp-test.sh" 2d "$log" "$@"
  if ! grep -q "could not compile\|STATUS_ACCESS_VIOLATION\|STATUS_STACK_BUFFER_OVERRUN\|error: linking" "$log"; then break; fi
  cp "$log" "$log.try$i"; sleep 150
done
