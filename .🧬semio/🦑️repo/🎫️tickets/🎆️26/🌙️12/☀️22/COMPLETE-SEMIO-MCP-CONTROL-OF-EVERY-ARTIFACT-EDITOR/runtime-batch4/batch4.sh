#!/bin/sh
# Runs inside `native-cargo.sh --hold`: applies the stale-law fixes, runs the two packages and restores the copy when something does not compile or a law fails that did not fail before.
cd /Users/ueli/Documents/semio || exit 1
S="$(cd "$(dirname "$0")" && pwd)"
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE*)"
K="$PWD/.cache/native-mcp/batch4-backup"; rm -rf "$K"; mkdir -p "$K"
C="$PWD/.cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
B="🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7"; U="🖥️host/🔀️post-turn-relay"
files="$B/🧭️ribbon-menus-and-surface-context/🦀️.rs $B/🗒️peers-clipboard-and-history-panel/🦀️.rs $U/🎟️unit/🌱️canonical.rs $U/🎟️unit/🦀️.rs $U/🎟️unit/📥️input.rs $U/🎟️unit/🏷️job.rs $U/🌱️native-admission/🔐️query-lease-tests.rs"
i=0; for f in $files; do i=$((i+1)); cp "$C/$f" "$K/$i" || exit 1; done
restore() { i=0; for f in $files; do i=$((i+1)); cp "$K/$i" "$C/$f"; done; echo "error: $1, copy restored"; exit 1; }
python3 "$S/apply.py" || restore "the laws did not apply"
NATIVE_FIRST=1 python3 "$T/test-each.py" runtime-batch4 --limit=420 semio-plugin-tests-12-2 semio-plugin-host-post-turn-relay
R="$T/🗑️generated/shared"
grep -q "DOES NOT COMPILE" "$R/runtime-batch4.txt" && restore "a package does not compile"
failed() { sed -n 's/^ *FAILED \([^ ]*\) .*/\1/p' "$@" | sort -u; }
failed "$R/runtime-refusal.txt" "$R/runtime-batch.txt" > "$K/before"; failed "$R/runtime-batch4.txt" > "$K/after"
new="$(comm -13 "$K/before" "$K/after")"; [ -z "$new" ] || restore "newly failing: $new"
echo "batch 4 applied; still failing: $(wc -l < "$K/after")"
