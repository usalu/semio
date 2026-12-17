#!/bin/sh
T="$(cd "$(dirname "$0")" && pwd)"
cd "$T/../../../../../../.." || exit 1
LOG="$T/🗑️generated/authenticated-cad-$(date +%Y%m%dT%H%M%S).log"
HUB_CAD_ROOT_E2E=1 SEMIO_SOURCE_SNAPSHOT_MODE=on SEMIO_LANGUAGE=en repo run os-hub-ts:test-authenticated-cad --configuration=release "$@" >"$LOG" 2>&1
STATUS=$?
echo "EXIT=$STATUS" >>"$LOG"
exit "$STATUS"
