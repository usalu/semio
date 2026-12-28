#!/usr/bin/env bash
# Typechecks the TypeScript files of `image-need-stage` and `ready-tests-repair-stage` on the lower stages, then runs the test files the repair stage edits; exit 0 only when both pass.
set -uo pipefail
export SEMIO_REPO_SELF_REINSTALL=off
T="$(cd "$(dirname "$0")" && pwd)"
R='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready'
python3 -I "$T/image-need-compose.py" || exit 100
cd /Users/ueli/Documents/semio || exit 100
nice -n 15 repo stage typecheck "$HOME/.local/share/semio/image-need-check-stage" --language en -- "$R/🟦️.ts" "$R/🧪️tests/💽️disk-recovery/image-need-stage.test.ts" "$R/🧪️tests/🔂️stage-attempts/🟦️.test.ts" "$R/🧪️tests/🔄️refresh/🟦️.ts" "$R/📦️dependency-capacity/🧪️tests/🟦️.ts" "$R/🩹️degraded/🧪️tests/🔬️probe.test.ts"
types=$?
nice -n 15 repo stage test "$HOME/.local/share/semio/image-need-check-stage" --language en -- "$R/📦️dependency-capacity/🧪️tests/🟦️.ts" "$R/🧪️tests/🔄️supervisor-reload/🟦️.ts" "$R/🧪️tests/🛑️disk-guard/🟦️.ts" "$R/🧪️tests/🪜️memory-admission/🟦️.ts" "$R/🧪️tests/🧷️failure-log/🟦️.ts"
tests=$?
echo "== typecheck exit $types, tests exit $tests"
[ $types -eq 0 ] && [ $tests -eq 0 ]
