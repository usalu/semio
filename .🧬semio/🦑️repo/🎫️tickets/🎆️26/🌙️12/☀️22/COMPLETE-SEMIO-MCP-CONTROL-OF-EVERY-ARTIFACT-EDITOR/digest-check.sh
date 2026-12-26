# Compiles and tests the bulk record digest tree: one build turn, output in 🗑️generated/digest-bulk/<name>.log. sh digest-check.sh <name> [cargo test arguments…]
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; O="$T/🗑️generated/digest-bulk"; mkdir -p "$O"; name="$1"; shift
NATIVE_FIRST=1 NATIVE_NEXT="${NATIVE_NEXT:-1}" NATIVE_SOURCE="$PWD/.cache/native-mcp/digest" sh "$T/native-cargo.sh" test --offline --no-fail-fast "$@" --target-dir "$PWD/.cache/native-mcp/t/night" --config "build.build-dir=\"$PWD/.cache/native-mcp/b/night\"" ${TEST_ARGS:+-- $TEST_ARGS} > "$O/$name.log" 2>&1
echo "exit $?" >> "$O/$name.log"
