#!/bin/sh
# Runs inside `native-cargo.sh --hold`: brings the storage guard and its law into the copy and runs the native folder-storage durability laws.
cd /Users/ueli/Documents/semio || exit 1
S="$(cd "$(dirname "$0")" && pwd)"
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE*)"
python3 "$S/apply.py" copy && python3 "$S/add-law.py" copy || exit 1
export SEMIO_TEST_ARTIFACT_DIR="$PWD/.cache/native-mcp/test-artifacts"
NATIVE_FIRST=1 sh "$T/native-cargo.sh" test --offline -p semio-os-store-sync-native --lib -- history failed_folder_flush compaction newest_folder_archive folder_pair
