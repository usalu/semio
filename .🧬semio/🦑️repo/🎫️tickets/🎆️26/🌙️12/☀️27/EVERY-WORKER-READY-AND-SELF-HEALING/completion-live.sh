#!/bin/sh
# The stage-completion test of the readiness loop on live text, to tell an old red from a new one of repeat-pause-stage.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_TEST_FILE_OFFLOAD=never
nice -n 15 repo test-file --language=en "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🧾️stage-completion/🟦️.ts"; a=$?
echo "stage-completion on live exit $a"; exit $a
