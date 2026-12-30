#!/bin/sh
export SEMIO_LAND_REMOTE=never
# The missing-file cause and wait on missing-file-cause-stage (repeat-pause-stage plus the second step).
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready"
set -- \
 "$R/⏸️repeat-pause/🧪️tests/🟦️.test.ts" \
 "$R/⏸️repeat-pause/🧪️tests/🔄️loop.test.ts" \
 "$R/🔬️stage-cause/🧪️tests/🟦️.test.ts" \
 "$R/🧪️tests/🔬️stage-cause/🟦️.ts" \
 "$R/🌬️source-in-flux/🧪️tests/🟦️.test.ts" \
 "$R/📣️blocker-report/🧪️tests/🟦️.test.ts" \
 "$R/🧪️tests/🟦️.ts" \
 "$R/🧪️tests/🧷️failure-log/🟦️.ts" \
 "$R/🩹️degraded/🧪️tests/loop.test.ts" \
 "$R/🩹️degraded/🧪️tests/🟦️.ts" \
 "$R/🧪️tests/🔄️refresh/🟦️.ts" \
 "$R/🧪️tests/🧱️source-transient/🟦️.ts" \
 "$R/🧪️tests/⌛️yield-limit/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$@" || exit 75
nice -n 15 repo stage test "$HOME/.local/share/semio/missing-file-cause-stage" --language en -- "$@"; a=$?
echo "missing file cause exit $a"; exit $a
