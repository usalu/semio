# Compiles and tests store-b (design B): one build turn, output in 🗑️generated/store-b/<name>.log. sh store-b-check.sh <name> [cargo test arguments…]
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; O="$T/🗑️generated/store-b"; mkdir -p "$O"; name="$1"; shift
[ $# -gt 0 ] || set -- -p semio-os-store-sync-tests-2 -p semio-os-store-ledger -p semio-os-history
NATIVE_FIRST=1 NATIVE_NEXT="${NATIVE_NEXT:-1}" NATIVE_SOURCE="$PWD/.cache/native-mcp/${STORE_TREE:-store-b}" sh "$T/native-cargo.sh" test --offline --no-fail-fast --target-dir "$PWD/.cache/native-mcp/t/night" --config "build.build-dir=\"$PWD/.cache/native-mcp/b/night\"" "$@" > "$O/$name.log" 2>&1
echo "exit $?" >> "$O/$name.log"
