#!/bin/sh
# The tests of the promotion cause and its readers (serve verdict, flight, worker, launcher refusal, stored serving and failure records) and the types of the changed files, with promotion-exit-cause-stage.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/promotion-exit-cause-stage"; R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution"
C="$R/🚀️offload/🔬️checkout-test"; Y="$R/🛰️sidecar/🚦️ready"
python3 -I "$(dirname "$0")/banned-check.py" "$C/🩺️cause/🧪️tests/🟦️.ts" "$C/🍽️serves/🧪️tests/🟦️.ts" "$C/🛫️flight/🧪️tests/🟦️.ts" "$C/🧪️tests/🟦️.ts" "$C/🧪️tests/wait-note.test.ts" "$R/🛰️agent/🩹️launcher-refusal/🧪️tests/🔌️worker/🟦️.ts" "$Y/🍽️serving/🧪️tests/🟦️.ts" || exit 75
nice -n 15 repo stage test "$S" --language en -- "$C/🩺️cause/🧪️tests/🟦️.ts" "$C/🍽️serves/🧪️tests/🟦️.ts" "$C/🛫️flight/🧪️tests/🟦️.ts" "$C/🧪️tests/🟦️.ts" "$C/🧪️tests/wait-note.test.ts" "$R/🛰️agent/🩹️launcher-refusal/🧪️tests/🔌️worker/🟦️.ts" "$Y/🍽️serving/🧪️tests/🟦️.ts"; a=$?
nice -n 15 repo stage typecheck "$S" --language en -- "$C/🩺️cause/🟦️.ts" "$C/🩺️cause/🧪️tests/🟦️.ts" "$C/👷️worker/🟦️.ts" "$Y/🍽️serving/🟦️.ts" "$Y/🍽️serving/🧪️tests/🟦️.ts"; b=$?
echo "promotion-exit-cause tests exit $a, typecheck exit $b"
sh "$(dirname "$0")/mesh-reply-decoding-checks.sh"
sh "$(dirname "$0")/stream-decoding-types.sh"; [ $a -eq 0 ] && [ $b -eq 0 ]
