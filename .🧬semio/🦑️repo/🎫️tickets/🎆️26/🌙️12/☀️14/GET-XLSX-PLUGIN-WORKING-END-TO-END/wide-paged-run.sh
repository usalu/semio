#!/bin/zsh
set -euo pipefail
ticket=${0:A:h}
root=${ticket%%/.🧬semio/*}
prior="$root/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR"
out="$ticket/🗑️generated/wide-strings"
export SEMIO_PLUGIN_CATALOG="$root/.cache/b/p/m/browser/prototype/sessions/stdio-xlsx"
export S_DATA_DIR="$ticket/🗑️generated/f"
export SEMIO_XLSX_TEST_LOW_MEMORY=1
export XLSX_WIDE_SKIP_APPLY=1
cd "$root"
bash "$prior/claude-fulls-serve.sh" stdio-xlsx 6279 >"$out/paged-vite.log" 2>&1 &
vite=$!
trap 'kill "$vite" 2>/dev/null || true' EXIT
for probe in {1..120}; do
  if lsof -nP -a -p "$vite" -iTCP:6279 -sTCP:LISTEN >/dev/null 2>&1; then break; fi
  kill -0 "$vite" 2>/dev/null || { tail -25 "$out/paged-vite.log"; exit 60; }
  sleep 2
done
lsof -nP -a -p "$vite" -iTCP:6279 -sTCP:LISTEN >/dev/null 2>&1 || exit 60
repo tools exec --light bun -- "$ticket/wide-strings-browser.ts" http://127.0.0.1:6279/ small 2>&1 | tee "$out/paged-small-browser.log"
repo tools exec --light bun -- "$ticket/wide-strings-browser.ts" http://127.0.0.1:6279/ 2>&1 | tee "$out/paged-browser.log"
repo tools exec --light uv -- run --with openpyxl==3.1.5 python "$ticket/wide-grid-oracle.py" 2>&1 | tee "$out/paged-openpyxl.log"
