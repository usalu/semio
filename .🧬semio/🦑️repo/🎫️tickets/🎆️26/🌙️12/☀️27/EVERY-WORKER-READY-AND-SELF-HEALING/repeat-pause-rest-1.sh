#!/bin/sh
# The other readiness tests that drive the loop, on repeat-pause-stage, part 1: nearest to the loop first.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready"
set -- \
 "$R/🧪️tests/✋️held-stages/🟦️.ts" \
 "$R/🧪️tests/🔁️resume/🟦️.ts" \
 "$R/🧪️tests/🧾️stage-completion/🟦️.ts" \
 "$R/🧪️tests/🌅️first-ready/🟦️.ts" \
 "$R/🧪️tests/🚪️heal-door/🟦️.ts" \
 "$R/🧪️tests/🪜️step-overdue/🟦️.ts" \
 "$R/🧪️tests/🔄️supervisor-reload/🟦️.ts" \
 "$R/🧪️tests/💓️liveness/🟦️.ts" \
 "$R/🧪️tests/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$@" || exit 75
nice -n 10 repo stage test "$HOME/.local/share/semio/repeat-pause-stage" --language en -- "$@"; a=$?
echo "repeat-pause-rest-1 exit $a"; exit $a
