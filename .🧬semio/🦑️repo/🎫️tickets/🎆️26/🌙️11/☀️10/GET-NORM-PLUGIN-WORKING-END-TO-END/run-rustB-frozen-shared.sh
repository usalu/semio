#!/bin/sh
# 🧊️ Runs the 18 shared norm packages from the frozen tree with the overlay, in the slot the coordinator gives.
# Same frozen tree, store, configuration and semio-framework-value/testkit as the norm runs, so the broker can reuse their warm lane and units.
# Rule for every run: never narrow the -p list, only the test filter. Fewer packages unify fewer features and rebuild the framework under them.
# Output: 🗑️generated/rustB-frozen-shared-norm.txt
set -u
TICKET=$(cd "$(dirname "$0")" && pwd)
cd "$TICKET/../../../../../../.." || exit 1
python3 -I "$TICKET/norm-frozen-apply-rustB.py" --arena || exit 2
MANIFEST="$HOME/norm-frozen/✏️s/🔌️plugins/📕️norm/Cargo.toml"
locked() { repo cargo --store=shared --configuration=prototype --parallelism=1 --language=en -- metadata --offline --locked --format-version 1 --manifest-path "$MANIFEST" >/dev/null 2>&1; }
locked || { repo cargo --store=shared --configuration=prototype --parallelism=1 --language=en -- update --workspace --offline --manifest-path "$MANIFEST"; locked || { echo "the lock does not fit the frozen state" >&2; exit 2; }; }
SEMIO_OFFLOAD=distribute repo capacity run --memory=1700 --cpu=4 -- repo cargo --store=shared --configuration=prototype --parallelism=12 --language=en -- test --manifest-path "$MANIFEST" -p semio-s-plugin-norm-mechanics -p semio-s-plugin-norm-mechanics-applied -p semio-s-plugin-norm-structural-scene -p semio-s-plugin-norm-structural-scene-meshing -p semio-s-plugin-norm-structural-scene-case-kit -p semio-s-plugin-norm-structural-scene-foundation -p semio-s-plugin-norm-results-config -p semio-s-plugin-norm-viewport-config -p semio-s-plugin-norm-app-surface-live-editor -p semio-s-plugin-norm-app-surface-live-editor-tests -p semio-s-plugin-norm-app-surface -p semio-s-plugin-norm-app-surface-live-core -p semio-s-plugin-norm-app-surface-entity-editing -p semio-s-plugin-norm-app-surface-interaction-topology -p semio-s-plugin-norm-app-surface-panels -p semio-s-plugin-norm-app-surface-panels-inspection -p semio-s-plugin-norm-app-surface-themes -p semio-s-plugin-norm-app-surface-viewport3d --features semio-framework-value/testkit --no-fail-fast --all-targets --locked > "$TICKET/🗑️generated/${RUSTB_OUTPUT:-rustB-frozen-shared-norm.txt}" 2>&1
echo "frozen-shared-norm exit $?" >> "$TICKET/🗑️generated/rustB-patched-batches.txt"
