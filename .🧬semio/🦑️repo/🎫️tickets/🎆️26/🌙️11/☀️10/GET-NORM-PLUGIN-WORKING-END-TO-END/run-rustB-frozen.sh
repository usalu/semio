#!/bin/sh
# 🧊️ Runs the shared norm test batches from the frozen tree (norm-frozen-build-2026-12-22.md).
# Output: 🗑️generated/rustB-patched-shared-norm.txt
set -u
TICKET=$(cd "$(dirname "$0")" && pwd)
REPO=$(cd "$TICKET/../../../../../../.." && pwd)
OUT="$TICKET/🗑️generated"
FROZEN=$(sed -n 's/^FROZEN = os.path.expanduser("~\/\(.*\)")$/\1/p' "$TICKET/norm-frozen-sync.py")
NORM="$HOME/$FROZEN/✏️s/🔌️plugins/📕️norm"
[ -n "$FROZEN" ] && [ -f "$HOME/$FROZEN/.frozen-at" ] || { echo "no frozen tree" >&2; exit 2; }
cd "$REPO" || exit 1
booked() {
  name=$1; manifest=$2; shift 2
  SEMIO_OFFLOAD=never repo capacity run --memory=1700 --cpu=4 -- repo cargo --store=shared --configuration=prototype --parallelism=4 --language=en -- test --manifest-path "$manifest" "$@" --no-fail-fast --all-targets --locked > "$OUT/rustB-patched-$name.txt" 2>&1
  code=$?
  echo "$name exit $code" >> "$OUT/rustB-patched-batches.txt"
}
packages=""
for p in mechanics mechanics-applied structural-scene structural-scene-meshing structural-scene-case-kit structural-scene-foundation results-config viewport-config app-surface-live-editor app-surface-live-editor-tests app-surface app-surface-live-core app-surface-entity-editing app-surface-interaction-topology app-surface-panels app-surface-panels-inspection app-surface-themes app-surface-viewport3d; do packages="$packages -p semio-s-plugin-norm-$p"; done
booked shared-norm "$NORM/Cargo.toml" $packages
