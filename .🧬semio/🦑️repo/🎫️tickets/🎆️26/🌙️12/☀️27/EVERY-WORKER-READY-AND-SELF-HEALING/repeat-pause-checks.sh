#!/bin/sh
# The repeat pause under repeat-pause-stage (on top of readiness-yield-limit-stage). Usage: repeat-pause-checks.sh test|typecheck, each through hub-slot.py.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/repeat-pause-stage"
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready"
if [ "$1" = typecheck ]; then nice -n 15 repo stage typecheck "$S" --language en; a=$?; echo "repeat pause typecheck exit $a"; exit $a; fi
set -- "$R/⏸️repeat-pause/🧪️tests/🟦️.test.ts" "$R/⏸️repeat-pause/🧪️tests/🔄️loop.test.ts" "$R/🧪️tests/⌛️yield-limit/🟦️.ts" "$R/🩹️degraded/🧪️tests/🟦️.ts" "$R/🩹️degraded/🧪️tests/🟦️.test.ts" "$R/🩹️degraded/🧪️tests/loop.test.ts" "$R/🩹️degraded/🧪️tests/🔬️probe.test.ts" "$R/🧪️tests/🔄️refresh/🟦️.ts" "$R/🧪️tests/🧱️source-transient/🟦️.ts" "$R/🧪️tests/🔂️stage-attempts/🟦️.test.ts" "$R/🥇️kept-failure/🧪️tests/🟦️.test.ts" "$R/🔬️stage-cause/🧪️tests/🟦️.test.ts" "$R/🧪️tests/🔬️stage-cause/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$@" || exit 75
nice -n 15 repo stage test "$S" --language en -- "$@"; a=$?
echo "repeat pause tests exit $a"; exit $a
