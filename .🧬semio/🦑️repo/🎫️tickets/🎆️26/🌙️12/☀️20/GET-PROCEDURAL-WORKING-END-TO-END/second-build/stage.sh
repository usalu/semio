#!/bin/bash
# 🥈️ Stages the second build (stacks C and D and the chosen part of E, patches.txt) on a clone of the capture that holds stacks A and B, resolves the locks there and seals the result; compiles nothing and leaves the live tree untouched. Usage: stage.sh [<capture that fixed the first build> [<extra patch>...]] ; the fixes are what that capture changed against FIRST. Prints the new root and writes it to root.txt.
# @see ../second-build-plan.md
set -eu
here="$(cd "$(dirname "$0")" && pwd)"; ticket="$(dirname "$here")"; root="$(cd "$ticket/../../../../../../.." && pwd)"
BASE="${BASE:-$HOME/.l/3f08/c/90a4284d8418}"; FIRST="${FIRST:-$HOME/.l/3f08/c/194f6609cf16}"; fixed="${1:-$FIRST}"; [ $# -eq 0 ] || shift
for capture in "$BASE" "$FIRST" "$fixed"; do [ -f "$capture/.snapshot.rows" ] || { echo "no capture: $capture" >&2; exit 2; }; done
export SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off
out="$ticket/🗑️generated/second-build/run"; work="$(dirname "$BASE")/.stage-second-$$"
trap 'chmod -R u+w "$work" 2>/dev/null; rm -rf "$work"' EXIT
rm -rf "$out"; mkdir -p "$out"
cp -c -R -p "$BASE" "$work"; chmod -R u+w "$work"
python3 -I "$here/fixes.py" "$FIRST" "$fixed" > "$out/fixes.patch"
patches=(); while IFS= read -r line; do [ -z "$line" ] || patches+=("$ticket/$line"); done < "$here/patches.txt"
[ ! -s "$out/fixes.patch" ] || patches+=("$out/fixes.patch")
patches+=("$@")
for diff in "${patches[@]}"; do
  (cd "$work" && patch -p1 -f -F0 -E --no-backup-if-mismatch -i "$diff") > "$out/apply.log" 2>&1 || { grep -v '^patching file' "$out/apply.log" >&2; echo "rejected: $diff" >&2; exit 1; }
done
for diff in "${patches[@]}"; do awk '/^--- / { old = $0; next } /^\+\+\+ / && old != "" { for (i = 0; i < 2; i++) { line = i ? $0 : old; line = substr(line, 5); sub(/\t.*$/, "", line); if (line != "/dev/null") { sub(/^[^\/]*\//, "", line); print line } } } { old = "" }' "$diff"; done | sort -u > "$out/files"
python3 -I "$ticket/add-members.py" "$work" | sed '/^$/d' >> "$out/files"
workspaces=("." "✏️s" "🧰️framework" "🌎️hub")
while IFS= read -r workspace; do workspaces+=("$workspace"); done < <(cd "$work" && for manifest in "✏️s/🔌️plugins/🌊️flow/🧩️extensions"/*/Cargo.toml "✏️s/🔌️plugins/📖️playbook/🧩️extensions"/*/Cargo.toml; do [ -e "$manifest" ] && dirname "$manifest"; done)
for workspace in "${workspaces[@]}"; do
  [ -f "$work/$workspace/Cargo.lock" ] || continue
  python3 -I "$here/lock-needed.py" "$BASE" "$work" "$workspace" "$out/files" || continue
  (cd "$root" && repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path "$work/$workspace/Cargo.toml") > "$out/lock.log" 2>&1 < /dev/null || { echo "lock not resolved: $workspace" >&2; grep -E '^error' -A8 "$out/lock.log" >&2; exit 1; }
  cmp -s "$BASE/$workspace/Cargo.lock" "$work/$workspace/Cargo.lock" || echo "${workspace#.}/Cargo.lock" | sed 's#^/##' >> "$out/files"
done
bun="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
files=(); while IFS= read -r file; do if [ -e "$work/$file" ] || [ -e "$BASE/$file" ]; then files+=("$file"); fi; done < <(sort -u "$out/files")
(cd "$work" && "$bun" "$ticket/derive-capture.ts" "$BASE" "${files[@]}") > "$out/capture.json"
sed -E 's/.*"root":"([^"]+)".*/\1/' "$out/capture.json" | tee "$here/root.txt"
