#!/bin/sh
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# The TypeScript tests of why-not-ready-present-stage, with the two stages it follows below it. Rust and publishing are not part of it.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "why-not-ready-native-stage" nice -n 15 repo stage test "$HOME/.local/share/semio/why-not-ready-native-stage" --language en -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🧪️tests/🟦️.ts"; a=$?
echo "present tests exit $a"; exit $a
