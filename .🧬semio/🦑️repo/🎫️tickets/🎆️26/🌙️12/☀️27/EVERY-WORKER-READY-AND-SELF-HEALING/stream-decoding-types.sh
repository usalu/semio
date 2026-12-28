#!/bin/sh
# The types of mesh-reply-decoding-stage and stream-decoding-stage with all importers, by the in-memory check of fast-landings; runs inside a slot of the hub queue only.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
sh "$(dirname "$0")/exit-cause-types-again.sh"
nice -n 15 repo capacity run --memory=5120 -- node --max-old-space-size=8192 "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/type-check-stage.ts" mesh-reply-decoding-stage stream-decoding-stage; a=$?
echo "stream-decoding types of 41 files with importers: exit $a, typecheck done"; exit $a
