#!/usr/bin/env bash
# Tests and types of promotion-memory-wait-stage.
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1; cd /Users/ueli/Documents/semio || exit 100
S="$HOME/.local/share/semio/promotion-memory-wait-stage"; L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'
C="$L/🌐️remote-execution/🚀️offload/🔬️checkout-test"; Y="$L/🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving"; P="$L/🏛️sealed/🔁️promoter/🎟️capacity"
TESTS=("$C/🛫️flight/⏱️clock/🧪️tests/🟦️.ts" "$C/🛫️flight/🧪️tests/🟦️.ts" "$C/🍽️serves/🧪️tests/🟦️.ts" "$C/🩺️cause/🧪️tests/🟦️.ts" "$C/🧪️tests/🟦️.ts" "$Y/🧪️tests/🟦️.ts" "$P/🧪️tests/🟦️.ts" "$P/🧪️tests/degrade.test.ts")
nice -n 15 repo stage test "$S" --language en -- "${TESTS[@]}"; a=$?; echo "== tests exit $a"
nice -n 15 repo stage typecheck "$S" --language en -- "$C/🛫️flight/⏱️clock/🟦️.ts" "$C/🛫️flight/🪓️deadline/🟦️.ts" "$C/🛫️flight/🟦️.ts" "$C/👷️worker/🟦️.ts" "$C/🍽️serves/🟦️.ts" "$Y/🟦️.ts" "$P/🟦️.ts" "${TESTS[@]}"; b=$?; echo "== types exit $b"
[ $a -eq 0 ] && [ $b -eq 0 ]
