#!/bin/sh
# Runs inside `native-cargo.sh --hold`: adds the law and runs only it in semio-plugin-tests-12-2.
cd /Users/ueli/Documents/semio || exit 1
S="$(cd "$(dirname "$0")" && pwd)"
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE*)"
python3 "$S/add-law.py" || exit 1
NATIVE_FIRST=1 sh "$T/native-cargo.sh" test --offline --config 'target.aarch64-apple-darwin.runner=["/usr/bin/timeout","-s","KILL","300"]' -p semio-plugin-tests-12-2 --lib -- a_pending_preview_settles --nocapture >"$T/🗑️generated/runtime/preview.log" 2>&1
