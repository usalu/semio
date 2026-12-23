#!/bin/sh
# Runs inside `native-cargo.sh --hold`: brings the preview-refusal fix into the copy and runs the preview laws.
cd /Users/ueli/Documents/semio || exit 1
S="$(cd "$(dirname "$0")" && pwd)"
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE*)"
python3 "$S/apply.py" copy || exit 1
NATIVE_FIRST=1 python3 "$T/test-each.py" runtime-refusal --limit=420 semio-plugin-tests-12 semio-plugin-tests-12-2
