#!/bin/sh
# The test file of the checkout worker again with promotion-exit-cause-stage: live's text changed at 23:27 while the first run was being prepared; the stage was merged three-way at 23:37.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
F="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$F" || exit 75
nice -n 15 repo stage test "$HOME/.local/share/semio/promotion-exit-cause-stage" --language en -- "$F"; a=$?
echo "exit-cause again tests exit $a, typecheck not repeated"; exit $a
