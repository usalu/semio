#!/bin/sh
# 🧵️ One queue turn after head-check: the live folder storage into the build copy, one check of its crate and direct callers, then the storage laws.
# Queue it with: sh storage-check.sh queue — it waits until head-check's history_tail is in the copy, then takes its own turn.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
S="$T/🗑️generated/shared"; mkdir -p "$S"
H=".cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🦀️.rs"
if [ "$1" = queue ]; then
  until grep -q "pub async fn history_tail" "$H" && ! pgrep -f "sh .*head-check.sh" >/dev/null; do pgrep -f head-check.sh >/dev/null || { echo "head-check ended without history_tail in the copy"; exit 75; }; sleep 30; done
  NATIVE_FIRST=1 NATIVE_NEXT=3 NATIVE_MEMORY=2600 exec sh "$T/native-cargo.sh" --hold sh "$T/storage-check.sh"
fi
grep -q "pub async fn history_tail" "$H" || { echo "history_tail is not in the copy" >&2; exit 75; }
export NATIVE_FIRST=1 NATIVE_NEXT=3 NATIVE_MEMORY=2600 SEMIO_TEST_ARTIFACT_DIR="$PWD/.cache/native-mcp/test-artifacts"
K="$PWD/.cache/native-mcp/storage-backup"; rm -rf "$K"; mkdir -p "$K"
python3 "$T/storage-apply.py" --list > "$K/files" && python3 "$T/jobs-copy-backup.py" save "$K" || exit 1
python3 "$T/storage-apply.py" || { python3 "$T/jobs-copy-backup.py" restore "$K"; echo "error: apply, copy restored"; exit 1; }
sh "$T/native-cargo.sh" check --offline --keep-going --tests -p semio-os-store-sync -p semio-os-store-sync-native -p semio-os-mcp > "$S/storage-check.log" 2>&1 || { python3 "$T/jobs-copy-backup.py" restore "$K"; echo "error: check red, copy restored; see storage-check.log"; exit 1; }
rm -rf "$K"
echo CHECK-OK
sh "$T/native-cargo.sh" test --offline -p semio-os-store-sync-native --lib -- history failed_folder_flush compaction newest_folder_archive folder_pair append acknowledged head replay > "$S/storage-laws.log" 2>&1
code=$?; grep -E "^test |test result|panicked" "$S/storage-laws.log"; echo "laws exit $code"; exit $code
