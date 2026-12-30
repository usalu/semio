#!/bin/sh
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# Live text, no stage: the four files of stream-decoding with a red case that neither code nor an earlier live run explains.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_TEST_FILE_OFFLOAD=never
S="$HOME/.local/share/semio/stream-decoding-stage"
python3 -I "$(dirname "$0")/banned-check.py" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧟️orphan-images/🧪️tests/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🧾️owner-records/🛡️bounded-read/🧪️tests/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧮️phase-ledger/🧪️tests/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🧪️tests/🟦️.ts" || exit 75
a=0
for f in "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧟️orphan-images/🧪️tests/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🧾️owner-records/🛡️bounded-read/🧪️tests/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧮️phase-ledger/🧪️tests/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🧪️tests/🟦️.ts"; do timeout --signal=TERM 600 nice -n 15 repo test-file --language=en "$f"; b=$?; echo "live $f exit $b"; [ $b -eq 0 ] || a=1; done
echo "stream-decoding live comparison exit $a"; exit $a
