#!/bin/sh
# 🩺️ post-install-partition-check.sh <absolute path of the installed repo binary itself, not the launcher>: after `repo` was installed, checks without building, mounting or collecting that the compiler partition is mounted, its custody is taken with a lane mounted below it, the storage contract loads and reclaim has a plan. Exit 0 = all passed.
set -u
root=$(cd "$(dirname "$0")/../../../../../../.." && pwd)
binary=${1:?absolute path of the installed repo binary}
cd "$root"
failed=0
check() { if [ "$1" -eq 0 ]; then echo "PASS $2"; else echo "FAIL $2"; failed=1; fi; }

volumes=$(mount | grep -c "on $root/.cache/b/r/m")
mount | grep "on $root/.cache/b/r/m" | cut -c1-200
[ "$volumes" -ge 2 ]; check $? "compiler partition and at least one lane are mounted ($volumes volumes)"

answer=$(env -i HOME="$HOME" PATH=/usr/bin:/bin:/usr/sbin:/sbin SEMIO_TOOL_REPO="$binary" "$binary" --observe-compiler-capacity-history-v1 'semio_s_artifact_process_process3d_editor|host|library' 2>&1); code=$?
echo "$answer" | tail -3 | cut -c1-300
[ "$code" -eq 0 ]; check $? "storage contract loads (exit $code)"

manifest=$(ls -d "$HOME/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/"*en1990/Cargo.toml)
output=$("$binary" cargo --store=shared --configuration=prototype --parallelism=1 --language=en -- metadata --offline --no-deps --format-version 1 --manifest-path "$manifest" 2>&1 >/dev/null); code=$?
echo "$output" | grep -E 'partition|custody|refused|panicked|^error' | cut -c1-300
[ "$code" -eq 0 ] && ! echo "$output" | grep -qE 'compiler partition is unavailable|custody refused|custody of it was refused|panicked'
check $? "a Cargo session takes custody of the partition with the lane mounted (exit $code, no plain-store fallback)"

"$binary" cache gc --dry-run 2>&1 | grep -E 'rust:|lanes|held|Within|budget|refused|panicked' | head -12 | cut -c1-250
"$binary" cache gc --dry-run >/dev/null 2>&1; check $? "reclaim plans without error"

[ "$(mount | grep -c "on $root/.cache/b/r/m")" -eq "$volumes" ]; check $? "the same volumes are still mounted afterwards"
exit "$failed"
