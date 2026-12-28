#!/bin/sh
# The types of promotion-exit-cause-stage again, and its serving test, after the type repair in that test of 28 December.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/promotion-exit-cause-stage"
python3 -I "$(dirname "$0")/banned-check.py" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/🧪️tests/🟦️.ts" || exit 75
nice -n 15 repo stage test "$S" --language en -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/🧪️tests/🟦️.ts"; a=$?
nice -n 15 repo stage typecheck "$S" --language en -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🩺️cause/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🩺️cause/🧪️tests/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/🧪️tests/🟦️.ts"; b=$?
echo "exit-cause final tests exit $a, typecheck exit $b"; [ $a -eq 0 ] && [ $b -eq 0 ]
