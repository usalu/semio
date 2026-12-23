#!/bin/sh
# Runs inside `native-cargo.sh --hold`: core round 54 fixes of tests-12 and tests-12-2 (already applied live and in the copy), with the turn-future layouts of the same build.
cd /Users/ueli/Documents/semio || exit 1
S="$(cd "$(dirname "$0")" && pwd)"
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE*)"
python3 "$S/apply.py" && python3 "$S/law-gates.py" || exit 1
mkdir -p "$T/🗑️generated/runtime"
NATIVE_WRAPPER="$S/type-sizes-wrapper.sh" NATIVE_FIRST=1 python3 "$T/test-each.py" runtime-batch3 --limit=420 semio-plugin-tests-12 semio-plugin-tests-12-2
