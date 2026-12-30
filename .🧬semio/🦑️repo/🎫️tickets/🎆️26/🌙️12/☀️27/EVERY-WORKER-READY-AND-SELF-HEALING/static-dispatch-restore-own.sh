#!/bin/sh
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_SELF_REINSTALL=off
# The restored static-dispatch test on live code, then its types.
cd /Users/ueli/Documents/semio || exit 2
S="$HOME/.local/share/semio/static-dispatch-tests-restore-stage"; F="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️static-dispatch/🧪️tests/🟦️.test.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$F" || exit 75
timeout --signal=TERM 2400 python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "static-dispatch-tests-restore-stage" nice -n 15 repo stage test "$S" --language en -- "$F"; a=$?
echo "static-dispatch restored tests exit $a"; exit $a
