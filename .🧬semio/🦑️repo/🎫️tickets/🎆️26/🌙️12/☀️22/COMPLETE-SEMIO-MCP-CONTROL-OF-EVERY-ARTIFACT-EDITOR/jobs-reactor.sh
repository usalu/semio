#!/bin/sh
# 🧵️ One queue turn that brings the handed-back job pump into the build copy and runs the reactor turn laws again.
# Queue it as: NATIVE_FIRST=1 NATIVE_NEXT=3 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/jobs-reactor.sh"
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
F="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🧵️spawned-jobs/🦀️.rs"
cp "$F" ".cache/native-mcp/src/$F" || exit 1
export NATIVE_FIRST=1 NATIVE_MEMORY=2600
exec python3 "$T/test-each.py" jobs-reactor semio-plugin-reactor-turn
