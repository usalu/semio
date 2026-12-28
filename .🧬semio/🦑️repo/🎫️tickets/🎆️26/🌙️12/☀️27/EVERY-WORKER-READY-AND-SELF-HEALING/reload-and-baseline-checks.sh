#!/bin/sh
# The repaired reload test, and the six other test files that failed under stream-decoding-stage, here WITHOUT that stage: what fails here too is not its doing.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/reload-test-own-environment-stage"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
set -- "$L/🏗️build/🏡️resident/🧪️tests/🔄️reload/🟦️.ts" "$L/⚡️caching/🚀️bootstrap/📦️dependencies/🧪️tests/🟦️.ts" "$L/🎛️commands/🛠️dev/🚦️preflight/🧪️tests/🟦️.ts" "$L/🏗️build/🕸️graph/🕰️generations/🧾️owner-records/🛡️bounded-read/🧪️tests/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧮️phase-ledger/🧪️tests/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🧪️tests/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🧭️addresses/🧪️tests/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$@" || exit 75
nice -n 15 repo stage test "$S" --language en -- "$@"; a=$?
echo "reload and baseline tests exit $a"; exit $a
