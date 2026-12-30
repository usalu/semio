#!/bin/bash
# 🎭️ Applies patch stack B, C or D to a writable clone of a capture, resolves the locks there and seals the result as a new capture; the live tree, its stamps and the patch folders stay untouched. STAGE_FREEZE=<artifact folder> first runs freeze-without-missing-leaves.py on the clone (modules another machine declared but never published). Usage: stage-stack.sh <b|c|d> <capture> [<workspace folder>... to resolve instead of all] ; prints one JSON line with the new root.
set -eu
ticket="$(cd "$(dirname "$0")" && pwd)"; root="$(cd "$ticket/../../../../../../.." && pwd)"
stack="$1"; from="$2"; shift 2
[ -f "$from/.snapshot.rows" ] || { echo "no capture: $from" >&2; exit 2; }
export SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off
work="$(dirname "$from")/.stage-$$"; frozen="$ticket/🗑️generated/stage-$stack-$(date +%m%d-%H%M%S)"
trap 'chmod -R u+w "$work" 2>/dev/null; rm -rf "$work"' EXIT
mkdir -p "$frozen"
for folder in generation3d-next generation2d-next flow-extensions-next; do cp -R "$ticket/$folder" "$frozen/$folder"; done
cp -c -R -p "$from" "$work"; chmod -R u+w "$work"
if [ -n "${STAGE_FREEZE:-}" ]; then
  python3 "$ticket/generation3d-next/freeze-without-missing-leaves.py" "$work" "$STAGE_FREEZE" > "$frozen/freeze.log" 2>&1 || { tail -5 "$frozen/freeze.log" >&2; exit 1; }
  diff -rq "$from/$STAGE_FREEZE" "$work/$STAGE_FREEZE" | sed -nE "s#^Files $from/(.*) and .* differ\$#\1#p; s#^Only in $work/([^:]*): (.*)#\1/\2#p; s#^Only in $from/([^:]*): (.*)#\1/\2#p" > "$frozen/freeze.files"
fi
(cd "$work" && sh "$frozen/generation3d-next/apply-$stack.sh") > "$frozen/apply.log" 2>&1 || { tail -5 "$frozen/apply.log" >&2; exit 1; }
cat "$frozen"/🗑️generated/apply-backup-*.files | sort -u > "$frozen/files"
[ ! -s "$frozen/freeze.files" ] || { cat "$frozen/freeze.files" "$frozen/files" | sort -u > "$frozen/files.all" && mv "$frozen/files.all" "$frozen/files"; }
python3 -I "$ticket/add-members.py" "$work" | sed '/^$/d' >> "$frozen/files"
workspaces=("." "✏️s" "🧰️framework" "🌎️hub")
while IFS= read -r workspace; do workspaces+=("$workspace"); done < <(cd "$root" && for manifest in "✏️s/🔌️plugins/🌊️flow/🧩️extensions"/*/Cargo.toml "✏️s/🔌️plugins/📖️playbook/🧩️extensions"/*/Cargo.toml; do dirname "$manifest"; done)
if [ $# -gt 0 ]; then workspaces=("$@"); fi
for workspace in "${workspaces[@]}"; do
  [ -f "$work/$workspace/Cargo.lock" ] || continue
  (cd "$root" && repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path "$work/$workspace/Cargo.toml") > "$frozen/lock.log" 2>&1 < /dev/null || { echo "lock not resolved: $workspace" >&2; grep -E '^error' -A8 "$frozen/lock.log" >&2; exit 1; }
  cmp -s "$from/$workspace/Cargo.lock" "$work/$workspace/Cargo.lock" || echo "${workspace#.}/Cargo.lock" | sed 's#^/##' >> "$frozen/files"
done
bun="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
files=(); while IFS= read -r file; do if [ -e "$work/$file" ] || [ -e "$from/$file" ]; then files+=("$file"); fi; done < "$frozen/files"
(cd "$work" && "$bun" "$ticket/derive-capture.ts" "$from" "${files[@]}") | tee "$frozen/capture.json"
