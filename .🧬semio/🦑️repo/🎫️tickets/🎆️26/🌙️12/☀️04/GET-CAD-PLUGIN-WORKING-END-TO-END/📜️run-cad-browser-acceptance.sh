#!/bin/sh
T="$(cd "$(dirname "$0")" && pwd)"
cd "$T/../../../../../../.." || exit 1
mkdir -p "$T/🗑️generated"
LOG="$T/🗑️generated/browser-acceptance-$(date +%Y%m%dT%H%M%S).log"
SEMIO_LANGUAGE=en repo run @semio-tech/cad-cad-rs:test-browser-acceptance >"$LOG" 2>&1
STATUS=$?
echo "EXIT=$STATUS" >>"$LOG"
exit "$STATUS"
