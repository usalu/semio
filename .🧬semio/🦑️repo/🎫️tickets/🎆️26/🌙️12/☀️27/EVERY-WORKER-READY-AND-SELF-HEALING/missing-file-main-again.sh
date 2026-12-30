#!/bin/sh
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# The main readiness test again on missing-file-cause-stage: its one red of the first run was a load-timing stall case.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
F="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$F" || exit 75
python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "missing-file-cause-stage" nice -n 10 repo stage test "$HOME/.local/share/semio/missing-file-cause-stage" --language en -- "$F"; a=$?
echo "missing file main again exit $a"; exit $a
