#!/bin/sh
# 🏪️ One queue turn for the store failures and the load history: builds the test binaries once, runs them under a time limit, then prints the frame sizes of the store test crate.
# Queue it as: NATIVE_FIRST=1 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/store-run.sh"
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
S="$T/🗑️generated/shared"; mkdir -p "$S"
export NATIVE_FIRST=1 NATIVE_MEMORY=2600
for step in 1 2 4; do python3 "$T/store-apply-$step.py" .cache/native-mcp/src/ 2>>"$S/store-run-apply.log" || true; done
python3 "$T/store-apply-3.py" add 2>>"$S/store-run-apply.log"
sh "$T/native-cargo.sh" test --offline --no-run --no-fail-fast -p semio-os-store-tests-03 -p semio-framework-replication-history -p semio-os-history-record-decode-tests -p semio-plugin-tests-11-2 -p semio-plugin-tests-16 -p semio-os-mcp -p semio-os-mcp-probe-document -p semio-os-mcp-hub-remote -p semio-os-mcp-plugin-runtime > "$S/store-run-build.log" 2>&1
build=$?
python3 "$T/store-run-tests.py" "$S/store-run-build.log" > "$S/store-run-tests.txt" 2>&1
tests=$?
python3 "$T/store-apply-3.py" remove
[ ! -f "$T/type-sizes.sh" ] || MIN=1000 sh "$T/type-sizes.sh" semio-os-store-tests-03 "$S/store-run-type-sizes.txt"
echo "build $build tests $tests" >> "$S/store-run-tests.txt"
exit $((build + tests))
