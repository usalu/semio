#!/bin/sh
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# The repaired stage-completion test on live code.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
F="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🧾️stage-completion/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$F" || exit 75
python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "stage-completion-adopted-stage" nice -n 15 repo stage test "$HOME/.local/share/semio/stage-completion-adopted-stage" --language en -- "$F"; a=$?
echo "stage completion repair exit $a"; exit $a
