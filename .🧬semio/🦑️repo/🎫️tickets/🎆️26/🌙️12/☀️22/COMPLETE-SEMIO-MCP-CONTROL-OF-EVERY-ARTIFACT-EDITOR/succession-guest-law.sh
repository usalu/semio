#!/bin/sh
# 🔁️ Guest succession law in the build copy, inside the held turn: the apply script, the test files that are in live only, then the
# whole reactor-context crate. Log: 🗑️generated/integration/succession-guest.log
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; O="$T/🗑️generated/integration/succession-guest.log"
python3 "$T/runtime-succession/apply.py" copy || exit 1
R='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️receipt'
for f in "$R/🧪️tests/🦀️.rs" "$R/🧪️tests/🔁️succession/🦀️.rs" "$R/🧪️tests/🧫️fixtures/succession.json"; do
  [ -f "$f" ] && mkdir -p ".cache/native-mcp/src/$(dirname "$f")" && cp "$f" ".cache/native-mcp/src/$f"
done
NATIVE_FIRST=1 sh "$T/native-cargo.sh" test --offline --no-fail-fast --message-format=short -p semio-plugin-reactor-context >"$O" 2>&1; code=$?
grep -E ":[0-9]+: error|^error|^test result|FAILED|panicked" "$O" | grep -v "ok\. 0 passed" | head -20
exit "$code"
