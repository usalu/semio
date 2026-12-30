#!/bin/sh
# The role-scope tests on live text, after g1-m18 published three files of it on 29 December, 06:48.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_CHANGES=off
D="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup/🎯️role-scope/🧪️tests"
python3 -I "$(dirname "$0")/banned-check.py" "$D/lane-demand.test.ts" "$D/🟦️.ts" || exit 75
timeout --signal=TERM 2400 nice -n 15 repo test-file "$D/lane-demand.test.ts" "$D/🟦️.ts" --language=en; a=$?
echo "lane-demand live exit $a"; exit $a
