#!/bin/sh
# Diagnosis of the red producer cases: prints the first error and the leftover files (replaces producer-test-settles-CHECK-stage, which lacks our stage).
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
T="$(cd "$(dirname "$0")" && pwd)"; cd /Users/ueli/Documents/semio || exit 2
S="$HOME/.local/share/semio/producer-test-settles-CHECK-2-stage"; P="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/🏭️producer"
python3 -I "$T/banned-check.py" "$P/✏️inputs-change/🟦️.ts" "$P/🔁️reuse/🟦️.ts" || exit 75
timeout --signal=TERM 2400 python3 -I "$T/overlay-holds-stage.py" producer-test-settles-CHECK-2-stage nice -n 15 repo stage test "$S" --language en -- "$P/✏️inputs-change/🟦️.ts" "$P/🔁️reuse/🟦️.ts"; a=$?
echo "producer diagnosis exit $a"; exit $a
