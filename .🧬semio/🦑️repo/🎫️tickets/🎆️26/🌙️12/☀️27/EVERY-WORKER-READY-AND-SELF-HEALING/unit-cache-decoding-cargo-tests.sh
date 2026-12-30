#!/bin/sh
# The tests of unit-cache-decoding-stage that start rustc and Cargo through the wrapper it changes.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
U="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache"
set -- "$U/✅️complete/🧪️tests/🟦️.ts" "$U/🧪️tests/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$@" || exit 75
nice -n 15 repo stage test "$HOME/.local/share/semio/unit-cache-decoding-stage" --language en -- "$@"; a=$?
echo "unit-cache cargo tests exit $a"; exit $a
