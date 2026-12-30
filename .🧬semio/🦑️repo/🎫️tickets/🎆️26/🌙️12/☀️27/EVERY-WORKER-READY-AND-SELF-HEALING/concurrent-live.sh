#!/bin/sh
# The concurrent-build test on live text, no stage: does its reader miss the fixed start limit there too?
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_CHANGES=off
T="$(cd "$(dirname "$0")" && pwd)"; cd /Users/ueli/Documents/semio || exit 2
F="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🧪️tests/🟦️.ts"
python3 -I "$T/banned-check.py" "$F" || exit 75
timeout --signal=TERM 2400 nice -n 15 repo test-file "$F" --language en; a=$?; echo "concurrent live exit $a"; exit $a
