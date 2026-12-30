#!/bin/sh
# The three files of the repeat pause that changed after its first run.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready"
set -- "$R/⏸️repeat-pause/🧪️tests/🟦️.test.ts" "$R/⏸️repeat-pause/🧪️tests/🔄️loop.test.ts" "$R/🩹️degraded/🧪️tests/loop.test.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$@" || exit 75
nice -n 10 repo stage test "$HOME/.local/share/semio/repeat-pause-stage" --language en -- "$@"; a=$?
echo "repeat pause three exit $a"; exit $a
