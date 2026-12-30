#!/bin/sh
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# The read-oracle test alone, with the stage.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_TEST_FILE_OFFLOAD=never
S="$HOME/.local/share/semio/stream-decoding-stage"
python3 -I "$(dirname "$0")/banned-check.py" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔭️read-oracle/🧪️tests/🟦️.ts" || exit 75
timeout --signal=TERM 2400 python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "stream-decoding-stage" nice -n 15 repo stage test "$S" --language en -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔭️read-oracle/🧪️tests/🟦️.ts"; a=$?
echo "stream-decoding read-oracle exit $a"; exit $a
