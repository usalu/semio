#!/bin/bash
# 🧭️ The 47 browser journeys of generation2d against 6021, one browser at a time, after serve-2d.sh printed "[dev] serving generation2d". Stops if mount or examples fail. Usage: sh journeys-2d.sh.
set -u
ticket="$(cd "$(dirname "$0")/.." && pwd)" || exit 1
cd "$ticket/../../../../../../.." || exit 1
G="$ticket/🗑️generated"; mkdir -p "$G/served-a"
G="$G/served-a"
J='✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🧪️tests'
export SEMIO_TEST_SERVICE_ORIGIN=http://127.0.0.1:6021 SEMIO_TEST_FILE_OFFLOAD=never SEMIO_LANGUAGE=en
lsof -nP -iTCP:6021 -sTCP:LISTEN >/dev/null || { echo "nothing listens on 6021: run serve-2d.sh first" >&2; exit 1; }
run() { sysctl -n vm.swapusage; repo test-file -- "$J/$1/🟦️.ts" > "$G/$1.log" 2>&1; local s=$?; echo "$s $1" | tee -a "$G/verdicts.txt"; return $s; }
repo test-file -- "$J/🧮️operators/🟦️.test.ts" > "$G/operators-law.log" 2>&1; echo "$? operators-law" | tee -a "$G/verdicts.txt"
for n in '🏔️mount' '📚️examples'; do run "$n" || { echo "gate failed: $G/$n.log" >&2; exit 1; }; done
for n in '✏️edit' '📤️export' '↩️undo-redo' '🏗️build' '🧬️generate' '🌈️gradient-page' '📐️gradient-cad' '🔌️empty-export' '🛤️operators-path' '⭐️operators-star' '🔄️operators-pivot' \
  '👁️preview-shapes-1' '👁️preview-shapes-2' '👁️preview-paths-1' '👁️preview-sources-1' '👁️preview-path-edit-1' '👁️preview-path-grow-1' '👁️preview-path-measure-1' '👁️preview-style-1' '👁️preview-paint-1' '👁️preview-transform-1' '👁️preview-transform-2' '👁️preview-transform-3' '👁️preview-array-1' '👁️preview-inspect-1' '👁️preview-inspect-2' '👁️preview-export-operators-1' '👁️preview-two-1' '👁️preview-two-2' '👁️preview-two-3' '👁️preview-two-4' '👁️preview-two-5' '👁️preview-two-6' '👁️preview-list-1' '👁️preview-list-2' '👁️preview-list-3' '👁️preview-group-name' '👯️duplicate' '📦️group' '🔀️reconnect' '📋️copy-paste' '🗻️large-document' '🗂️export-formats' '📥️import-svg' '📥️import-dxf' '🏎️speed'; do
  SEMIO_SPEED_TABLE="$ticket/generation2d-next/c0-speed-table.md" run "$n"
done
grep -cv '^0 ' "$G/verdicts.txt"
