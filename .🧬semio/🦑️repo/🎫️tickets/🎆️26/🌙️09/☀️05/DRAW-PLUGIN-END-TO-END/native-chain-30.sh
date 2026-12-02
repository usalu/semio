#!/bin/sh
# 🧪️ Serial native Draw test chain for the 2026-11-30 pass: editor laws (both companions), write laws, the document-media idle law and the store returned-read regression; one capacity request at a time.
cd "$(dirname "$0")" || exit 1
export MEM="${MEM:-4200}"
W="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing"
python3 native-one-2026-11-28.py n30e "$W" test --no-fail-fast -p semio-s-artifact-draw-drawing-editor-tests -p semio-s-artifact-draw-drawing-editor-tests-2
python3 native-one-2026-11-28.py n30w "$W" test --no-fail-fast -p semio-s-artifact-draw-drawing-write
python3 native-one-2026-11-28.py n30d . test --no-fail-fast -p semio-plugin-document-media -- worker_idle_laws
python3 native-one-2026-11-28.py n30s . test --no-fail-fast -p semio-os-store-tests-02 -- store_close_waits_for_a_live_snapshot_read_then_retires_its_returned_owner store_close_releases_a_returned_read_before_its_displaced_root
echo "[DEBUG] native chain done $(date +%T)" >> 🗑️generated/native-30.status
