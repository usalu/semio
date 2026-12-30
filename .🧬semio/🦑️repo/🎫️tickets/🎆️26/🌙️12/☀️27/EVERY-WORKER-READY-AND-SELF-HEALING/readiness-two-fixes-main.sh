#!/bin/zsh
# The readiness main test again with readiness-two-fixes-stage: its one red case waits at most 5 s for the first line of a small shell program.
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_CHANGES=off
T="${0:A:h}"; cd /Users/ueli/Documents/semio || exit 2
F="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🟦️.ts"
python3 -I "$T/banned-check.py" "$F" || exit 75
uptime; timeout --signal=TERM 2580 python3 -I "$T/overlay-holds-stage.py" readiness-two-fixes-stage nice -n 10 repo stage test "$HOME/.local/share/semio/readiness-two-fixes-stage" --language en -- "$F"; a=$?; uptime
echo "readiness main again exit $a"; exit $a
