#!/bin/sh
# 🧪️ Puts host.py into gateway-src only while the build turn is held, tests its crate and takes it out again when the test fails: sh native-cargo.sh --hold sh stable-revision/try.sh
T="$(cd "$(dirname "$0")/.." && pwd)"; C=/Users/ueli/Documents/semio/.cache/native-mcp; O="$T/🗑️generated/window-refusal"; B="$O/host-before"; mkdir -p "$B"
M="$C/gateway-src/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp"
files="🏠️workspace/🧩️artifact-app-frames/🦀️.rs 🏠️workspace/🕰️artifact-history/🦀️.rs 🏠️workspace/🧩️artifact-app-frames/🧪️tests/🧫️fixtures/revision-part.json 🏠️workspace/🧪️tests/🧫️fixtures/history-verbs.json 🧬️schema/🕰️history-tool-schemas/🦀️.rs 🧬️schema/🔣️.json 🧬️schema/🟦️.ts 🏠️workspace/🧪️tests/🔬️long/🦀️.rs"
i=0; for f in $files; do i=$((i+1)); cp "$M/$f" "$B/$i"; done
python3 "$T/stable-revision/host.py" --root "$C/gateway-src" || exit 1
NATIVE_FIRST=1 NATIVE_SOURCE="$C/gateway-src" sh "$T/native-cargo.sh" test --offline --no-fail-fast -p semio-os-mcp-workspace --lib --target-dir "$C/t/night" --config "build.build-dir=\"$C/b/night\"" -- revision_part history_ > "$O/host.log" 2>&1; code=$?
echo "exit $code" >> "$O/host.log"
[ "$code" -eq 0 ] || { i=0; for f in $files; do i=$((i+1)); cp "$B/$i" "$M/$f"; done; echo "taken out again" >> "$O/host.log"; }
exit "$code"
