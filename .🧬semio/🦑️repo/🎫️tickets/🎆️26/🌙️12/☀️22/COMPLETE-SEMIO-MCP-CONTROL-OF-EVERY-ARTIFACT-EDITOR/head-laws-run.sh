#!/bin/sh
# 📇️ The head-on-load laws and the no-reload law against the packed note of set 2, inside the held turn.
# Log: 🗑️generated/integration/head-laws.log
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; O="$T/🗑️generated/integration/head-laws.log"
export SOAK_CATALOG="$PWD/.cache/native-mcp/src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"
NATIVE_FIRST=1 sh "$T/native-cargo.sh" test --offline --no-fail-fast -p semio-os-mcp --lib -- a_document_without_a_head gets_no_head postpones_the_head a_stored_head_or_an_appended_save --include-ignored >"$O" 2>&1; code=$?
grep -E "^test |test result|panicked|^error(\[|:)" "$O" | head -20
exit "$code"
