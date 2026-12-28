#!/bin/sh
# The test of the stream-text helper and the types of the mesh client that uses it, with mesh-reply-decoding-stage. No mesh or fleet-status test: they are banned.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/mesh-reply-decoding-stage"
sh "$(dirname "$0")/exit-cause-again.sh"
python3 -I "$(dirname "$0")/banned-check.py" "🧰️framework/🔨️modules/🏃️process/📥️capture/🔤️stream-text/🧪️tests/🟦️.ts" || exit 75
nice -n 15 repo stage test "$S" --language en -- "🧰️framework/🔨️modules/🏃️process/📥️capture/🔤️stream-text/🧪️tests/🟦️.ts"; a=$?
nice -n 15 repo stage typecheck "$S" --language en -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🕸️mesh/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/📥️capture/🔤️stream-text/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/📥️capture/🔤️stream-text/🧪️tests/🟦️.ts"; b=$?
echo "mesh-reply-decoding tests exit $a, typecheck exit $b"; [ $a -eq 0 ] && [ $b -eq 0 ]
