#!/bin/sh
# 🧪️ Inside a held build turn: compiles the test binaries of the given packages for track tools into a fresh stage, errors into 🗑️generated/tools-build.log. Usage (repo root): sh <this file> "<packages>"
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
stage=$(mktemp -d "$PWD/$ticket/🗑️generated/run.XXXXXX") || exit 3
echo "$stage" > "$ticket/🗑️generated/tools-stage"
SEMIO_TICKET_BUILD_LOCKED=1 SEMIO_TICKET_RUN_STAGE="$stage" SEMIO_TRACK=tools SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off sh "$ticket/🐍️cargo-multi-test.sh" "$1" > "$ticket/🗑️generated/tools-build.log" 2>&1
status=$?
echo "build exit $status"
grep -cE '^error' "$ticket/🗑️generated/tools-build.log"
exit $status
