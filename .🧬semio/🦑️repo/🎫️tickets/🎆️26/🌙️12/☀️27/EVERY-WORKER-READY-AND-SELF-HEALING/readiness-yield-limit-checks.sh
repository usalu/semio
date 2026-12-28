#!/bin/sh
# The bounded yield of a degraded worker, under readiness-yield-limit-stage: its new test, the degraded tests and the refresh test.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/readiness-yield-limit-stage"
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready"
set -- "$R/🧪️tests/⌛️yield-limit/🟦️.ts" "$R/🩹️degraded/🧪️tests/🟦️.ts" "$R/🩹️degraded/🧪️tests/🟦️.test.ts" "$R/🩹️degraded/🧪️tests/loop.test.ts" "$R/🩹️degraded/🧪️tests/🔬️probe.test.ts" "$R/🧪️tests/🔄️refresh/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$@" || exit 75
nice -n 15 repo stage test "$S" --language en -- "$@"; a=$?
echo "readiness yield limit tests exit $a"; exit $a
