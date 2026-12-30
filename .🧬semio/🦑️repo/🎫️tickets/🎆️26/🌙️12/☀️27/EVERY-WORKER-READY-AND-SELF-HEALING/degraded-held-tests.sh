#!/bin/sh
export SEMIO_REPO_SELF_REINSTALL=off
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# degraded-held-stage: the TypeScript tests (why-not-ready, retired state, worker report). One hub step.
cd /Users/ueli/Documents/semio || exit 2
F="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status"
set -- "$F/🩺️why-not-ready/🧪️tests/🟦️.ts" "$F/🧪️tests/🏷️retired-state/🟦️.ts" "$F/📝️worker-report/🧪️tests/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$@" || exit 75
python3 -I "$(dirname "$0")/overlay-holds-stage.py" "degraded-held-stage" timeout --signal=TERM 2580 nice -n 10 repo stage test "$HOME/.local/share/semio/degraded-held-stage" --language en -- "$@"; a=$?
echo "degraded held tests exit $a"; exit $a
