# Runs the replay initializer count on the measurement tree (.cache/native-mcp/digest): sh run.sh <name>
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; O="$T/🗑️generated/replay-count"; mkdir -p "$O"
NATIVE_FIRST=1 NATIVE_NEXT=0 NATIVE_SOURCE="$PWD/.cache/native-mcp/digest" sh "$T/native-cargo.sh" test --offline --manifest-path "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/Cargo.toml" -p semio-s-artifact-note-note-unit-tests --lib --target-dir "$PWD/.cache/native-mcp/t/night" --config "build.build-dir=\"$PWD/.cache/native-mcp/b/night\"" -- replay_units_by_stage --nocapture > "$O/$1.log" 2>&1
echo "exit $?" >> "$O/$1.log"
