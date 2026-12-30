#!/bin/sh
# 📋️ The English sweeps that wait on no new module, one browser after the other, each through `run-one.sh`.
T=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
idle=0
while [ "$idle" -lt 3 ]; do
  if pgrep -f "run-one.sh (t-large|mem)" >/dev/null; then idle=0; else idle=$((idle + 1)); fi
  sleep 5
done
export PDF_STEP_DEADLINE_MS="${PDF_STEP_DEADLINE_MS:-600000}"
run() { echo "== $1"; sh "$T/run-one.sh" "$@"; }
run old-fidelity sweep-fidelity new-en rich-en locked-en
run old-content sweep-content content-en inline-en structure-en props-en images picks selection clipboard-en clipboard-rectangle-en clipboard-selection-en refusals-en
run old-annotations sweep-annotations create annot forms res state glyph fontref mesh
run old-document sweep-document docA-en invalid-en inline-en transfer-en export-command-en large-en fixtures-en encrypt-en remove-encryption-en
run old-views sweep-views-history view-en obj-en deti-en rev-en pal-en det-en tedit-new-en tedit-overwrite-en tedit-back-en history-filter-en history-withdraw-en history-replay-en hedit-en undo-rail-en undo-keys-en fail-en cancel shell ckpt
run old-controls sweep-controls controls-en
echo QUEUE-DONE
