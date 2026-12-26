#!/bin/sh
# 📏️ The print-cost test of the clone norm-src, at the head of the build queue, in the night folders: sh measure.sh
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; L="$T/🗑️generated/norm"; mkdir -p "$L"
NATIVE_FIRST=1 NATIVE_NEXT=0 NATIVE_MEMORY=2600 NATIVE_SOURCE="$PWD/.cache/native-mcp/norm-src" sh "$T/native-cargo.sh" test --offline --manifest-path "✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/Cargo.toml" -p semio-s-artifact-norm-en1990-io-text --lib --target-dir "$PWD/.cache/native-mcp/t/night" --config "build.build-dir=\"$PWD/.cache/native-mcp/b/night\"" -- print_cost > "$L/print-cost.log" 2>&1
echo "exit $?" >> "$L/print-cost.log"
