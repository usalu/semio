#!/bin/sh
# The live test of the static dispatch: does the text g1-m21 published on 28 December at 22:30 fit the live source?
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
nice -n 15 repo test-file "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️static-dispatch/🧪️tests/🟦️.test.ts" --language en
echo "static dispatch live exit $?"
