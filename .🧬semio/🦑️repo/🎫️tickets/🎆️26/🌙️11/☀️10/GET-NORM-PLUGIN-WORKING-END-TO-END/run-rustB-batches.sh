#!/bin/sh
# 🧪️ Runs the scoped test batches one after another, one booked cargo run at a time (cargo-booking-2026-12-22.md), once per tree state.
# Usage: run-rustB-batches.sh unpatched|patched   Output: 🗑️generated/rustB-<label>-<batch>.txt and rustB-<label>-batches.txt
set -u
LABEL=${1:?unpatched or patched}
case "$LABEL" in unpatched|patched) ;; *) echo "unpatched or patched" >&2; exit 2 ;; esac
TICKET=$(cd "$(dirname "$0")" && pwd)
REPO=$(cd "$TICKET/../../../../../../.." && pwd)
OUT="$TICKET/🗑️generated"
mkdir -p "$OUT"
workspace() { cd "$REPO/$1" || exit 1; }
run() {
  batch=$1; shift
  grep -q "^$batch exit " "$OUT/rustB-$LABEL-batches.txt" 2>/dev/null && return
  packages=""
  for p in "$@"; do packages="$packages -p $p"; done
  SEMIO_OFFLOAD=never repo capacity run --memory=1700 --cpu=4 -- repo cargo --store=shared --configuration=prototype --parallelism=4 --language=en -- test $packages --no-fail-fast $( [ $batch = scene ] && echo '--all-targets' ) $( [ $batch = shared-json ] && echo '-- --show-output' ) > "$OUT/rustB-$LABEL-$batch.txt" 2>&1
  echo "$batch exit $?" >> "$OUT/rustB-$LABEL-batches.txt"
}
n=semio-s-plugin-norm
f=semio-framework
workspace "✏️s/🔌️plugins/📕️norm"
run compliance $n-compliance $n-compliance-core $n-compliance-tests $n-design-case $n-ndp $n-ndp-model
run tables $n-ndp-din16798 $n-ndp-din4108 $n-ndp-en1990 $n-ndp-en1991 $n-ndp-en1992 $n-ndp-en1993 $n-ndp-en1994 $n-ndp-en1995 $n-ndp-en1996 $n-ndp-en1997 $n-ndp-en1998 $n-ndp-en1999
run scene $n-mechanics $n-mechanics-applied $n-structural-scene $n-structural-scene-meshing $n-structural-scene-case-kit $n-structural-scene-foundation $n-results-config $n-viewport-config
run surface-a semio-s-artifact-norm-contract $n-app-surface-edit-rules $n-app-surface-outliner $n-app-surface-shell-hooks $n-app-surface-visual-chrome $n-app-surface-foundation $n-inspector-forms $n-i18n-census
run surface-b $n-app-surface-live-editor $n-app-surface-live-editor-tests $n-app-surface $n-app-surface-live-core
run surface-c $n-app-surface-entity-editing $n-app-surface-interaction-topology $n-app-surface-panels $n-app-surface-panels-inspection $n-app-surface-themes $n-app-surface-viewport3d
workspace "✏️s/🔌️plugins/📕️norm/🔮️oracles/🥒️steps/📦️packages/🦀️rust"
run oracle-steps $n-oracle-steps
workspace "🧰️framework"
run shared-value $f-value-native-decoding-tests $f-value-native-receiver-protocol $f-value-native-receiving-frame $f-value-control-contract
run shared-job $f-job $f-job-context $f-job-context-step $f-job-context-ledger $f-job-receiving $f-job-return-budget $f-actor-retained-context
run shared-json $f-pack-json $f-pack-json-core $f-pack-json-native-input
workspace "."
run shared-command semio-plugin-retained-command semio-plugin-retained-command-operation semio-plugin-retained-work
run shared-plugin-cadence semio-plugin-tests-14-2
run shared-plugin-progress semio-plugin-tests-16
workspace "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"
run shared-xlsx semio-s-artifact-stdio-xlsx-base-worksheet-edit
echo done >> "$OUT/rustB-$LABEL-batches.txt"
