#!/bin/sh
# Runs inside `native-cargo.sh --hold`: brings only the lifetime-grant and pending-slot hunks into the copy, runs the wake driver laws and checks the gateway channel and host crates; a red run restores the files.
cd /Users/ueli/Documents/semio || exit 1
S="$(cd "$(dirname "$0")" && pwd)"
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE*)"
K="$PWD/.cache/native-mcp/lifetime-backup"; rm -rf "$K"; mkdir -p "$K"
C="$PWD/.cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules"
files="🔌️plugin/🖥️host/🔔️wake/📃️policy/🦀️.rs 🔌️plugin/🖥️host/🔔️wake/📃️policy/📥️operation/🦀️.rs 🔌️plugin/🖥️host/🔔️wake/📃️policy/📥️operation/🪙️guest/🦀️.rs 🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs 🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️exchange-turns/🦀️.rs"
i=0; for f in $files; do i=$((i+1)); cp "$C/$f" "$K/$i" || exit 1; done
restore() { i=0; for f in $files; do i=$((i+1)); cp "$K/$i" "$C/$f"; done; echo "error: $1, copy restored"; exit 1; }
python3 "$S/apply.py" copy || restore "the hunks did not apply"
NATIVE_FIRST=1 python3 "$T/test-each.py" runtime-lifetime --limit=420 semio-plugin-host-wake-driver || restore "the wake driver laws are red"
NATIVE_FIRST=1 sh "$T/native-cargo.sh" check --offline --keep-going -p semio-os-mcp-plugin-runtime -p semio-plugin-host || restore "the gateway channel or host crate does not check"
echo "runtime-lifetime green"
