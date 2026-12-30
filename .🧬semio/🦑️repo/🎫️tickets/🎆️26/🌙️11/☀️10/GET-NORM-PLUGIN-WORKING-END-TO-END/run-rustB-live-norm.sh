#!/bin/sh
# 🧪️ Runs the 18 shared norm packages with their oracle tests from the live tree in one booked call.
# Output: 🗑️generated/rustB-patched-shared-norm-live.txt
set -u
TICKET=$(cd "$(dirname "$0")" && pwd)
REPO=$(cd "$TICKET/../../../../../../.." && pwd)
OUT="$TICKET/🗑️generated"
packages=""
for p in mechanics mechanics-applied structural-scene structural-scene-meshing structural-scene-case-kit structural-scene-foundation results-config viewport-config app-surface-live-editor app-surface-live-editor-tests app-surface app-surface-live-core app-surface-entity-editing app-surface-interaction-topology app-surface-panels app-surface-panels-inspection app-surface-themes app-surface-viewport3d; do packages="$packages -p semio-s-plugin-norm-$p"; done
cd "$REPO/✏️s/🔌️plugins/📕️norm" || exit 1
SEMIO_OFFLOAD=never repo capacity run --memory=1700 --cpu=4 -- repo cargo --store=shared --configuration=prototype --parallelism=4 --language=en -- test $packages --no-fail-fast --all-targets > "$OUT/rustB-patched-shared-norm-live.txt" 2>&1
echo "shared-norm-live exit $?" >> "$OUT/rustB-patched-batches.txt"
