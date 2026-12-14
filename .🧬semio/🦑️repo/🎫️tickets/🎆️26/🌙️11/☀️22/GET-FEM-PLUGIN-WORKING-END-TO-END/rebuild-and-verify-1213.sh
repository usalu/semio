#!/usr/bin/env bash
# 🔂️ Rebuilds and publishes the FEM component, reruns the given failing rows alone, then the full matrix. Usage: rebuild-and-verify-1213.sh <out-suffix>
T="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; G="$T/🗑️generated"; S="${1:-c}"
FEM_JOBS=4 bash "$T/fem-wasm-pipeline.sh" 20 || { echo "pipeline failed"; exit 1; }
mkdir -p "$G/full-1213$S"; cd "$T/matrix-v3"
node run.mjs 2d --only io.import-archive,role.viewer-editor --out "$(cygpath -m "$G/full-1213$S/r2d")" > "$G/full-1213$S/r2d.log" 2>&1
node run.mjs 3d --only role.viewer-editor --out "$(cygpath -m "$G/full-1213$S/r3d")" > "$G/full-1213$S/r3d.log" 2>&1
grep -hE '^(PASS|SLOW|FAIL|BOOT-HANG|ERROR)' "$G/full-1213$S/r2d.log" "$G/full-1213$S/r3d.log"
MATRIX_OUT="full-1213$S" bash "$T/full-matrix-2026-12-05.sh"
