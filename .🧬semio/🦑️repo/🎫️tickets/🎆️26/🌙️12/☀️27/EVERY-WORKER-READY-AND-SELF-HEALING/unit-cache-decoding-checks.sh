#!/bin/sh
# The relay test of unit-cache-decoding-stage, the closest tests of the compiler output it relays (announcements and real pipelined Cargo builds through the wrapper, linked announcements, the wrapper's own suite), then the types.
# Not here: ✅️complete/🧪️tests/🟦️.ts and 🧪️tests/🟦️.ts start rustc and Cargo; they run on a worker or in a Rust turn of lean-builds.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/unit-cache-decoding-stage"
U="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache"
set -- "$U/✅️complete/🧪️tests/🚰️relay/🟦️.ts" "$U/🧭️remap/🧪️tests/📣️announce/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$@" || exit 75
nice -n 15 repo stage test "$S" --language en -- "$@"; a=$?
nice -n 15 repo stage typecheck "$S" --language en -- "$U/✅️complete/🟦️.ts" "$U/📜️core.ts" "$U/📜️script.ts" "$U/✅️complete/🧪️tests/🚰️relay/🟦️.ts"; b=$?
echo "unit-cache-decoding tests exit $a, typecheck exit $b"; [ $a -eq 0 ] && [ $b -eq 0 ]
