#!/bin/sh
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_TEST_FILE_OFFLOAD=never
# The reclaim test itself with reclaim-test-types-stage, on the hub.
cd /Users/ueli/Documents/semio || exit 2
F="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧽️reclaim/🧪️tests/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$F" || exit 75
timeout --signal=TERM 2400 python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "reclaim-test-types-stage" nice -n 15 repo stage test "$HOME/.local/share/semio/reclaim-test-types-stage" --language en -- "$F"; a=$?
echo "reclaim test exit $a"; exit $a
