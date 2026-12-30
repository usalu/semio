#!/bin/sh
# 🔴️ The tests of points 6 and 7, second run, on live's own text: every file must end RED, by behaviour. Start through hub-slot.py.
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1 SEMIO_REAL_LAUNCHD_TESTS=0; unset SEMIO_CAS_ROOT
cd /Users/ueli/Documents/semio || exit 1
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'; D='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies'
S="$HOME/.local/share/semio/verdicts-red-CHECK-ONLY-stage"
python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "$S" timeout --signal=TERM 2580 repo stage test "$S" --language=en -- "$B/🔬️test-file/🧪️tests/🕳️nothing-ran/📮️answers.test.ts" "$B/🔬️test-file/🎯️affected/🧪️tests/🟦️.ts"
r=$?; echo "prove-verdicts-red exit $r $(date +%H:%M:%S)"; exit $r
