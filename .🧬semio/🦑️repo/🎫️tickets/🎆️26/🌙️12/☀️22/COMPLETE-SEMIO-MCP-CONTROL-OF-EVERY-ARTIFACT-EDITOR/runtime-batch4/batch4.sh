#!/bin/sh
# Runs inside `native-cargo.sh --hold`: the copy is only changed while no build reads it.
cd /Users/ueli/Documents/semio || exit 1
S="$(cd "$(dirname "$0")" && pwd)"
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE*)"
python3 "$S/apply.py" || exit 1
NATIVE_FIRST=1 python3 "$T/test-each.py" runtime-batch4 --limit=420 semio-plugin-tests-12-2 semio-plugin-host-post-turn-relay
