#!/bin/sh
# 🔁️ Compiles and runs the whole page editor suite whenever its sources changed, one result for every agent: editor-build-loop.sh
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; out="$T/🗑️generated/cargo"; root="$T/../../../../../../.."; mkdir -p "$out"; rm -f "$out/stop"
sources="$root/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf"
touch -t 202001010000 "$out/editor-build.begin"
while [ ! -e "$out/stop" ]; do
  if [ -n "$(find "$sources" -type f \( -name '*.rs' -o -name '*.toml' -o -name '*.json' \) -newer "$out/editor-build.begin" -print -quit)" ]; then
    CARGO_GATE_PRIORITY=3 CARGO_GATE_STAMP="$out/editor-build.begin" sh "$T/cargo-gate.sh" editor-build test --lib --no-fail-fast --manifest-path '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml' -p semio-s-artifact-stdio-pdf-page-editor-tests > "$out/editor-build.next" 2>&1
    { echo "SOURCES AS OF $(stat -f %Sm "$out/editor-build.begin")"; cat "$out/editor-build.next"; grep -aE '^test result|[.][.][.] FAILED' "$out/editor-build.log"; grep -aA3 'panicked at' "$out/editor-build.log" | cut -c1-500 | head -120; grep -aE -A14 '^error' "$out/editor-build.log" | head -400; } > "$out/editor-build.result.new"; mv "$out/editor-build.result.new" "$out/editor-build.result"
  fi
  sleep 10
done
