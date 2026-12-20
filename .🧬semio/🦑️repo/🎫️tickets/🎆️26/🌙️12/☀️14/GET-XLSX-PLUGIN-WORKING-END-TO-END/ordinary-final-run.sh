#!/bin/zsh
set -euo pipefail
ticket=${0:A:h}
root=${ticket%%/.🧬semio/*}
prior="$root/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR"
out="$ticket/🗑️generated/ordinary-final"
mkdir -p "$out"
export SEMIO_PLUGIN_CATALOG="$root/.cache/b/p/m/browser/prototype/sessions/stdio-xlsx"
export S_DATA_DIR="$ticket/🗑️generated/g"
export SEMIO_XLSX_TEST_LOW_MEMORY=1
export XLSX_ORACLE_PYTHON="$root/.venv/bin/python"
cd "$root"
bash "$prior/claude-fulls-serve.sh" stdio-xlsx 6280 >"$out/vite.log" 2>&1 &
vite=$!
trap 'kill "$vite" 2>/dev/null || true' EXIT
for probe in {1..120}; do
  if lsof -nP -a -p "$vite" -iTCP:6280 -sTCP:LISTEN >/dev/null 2>&1; then break; fi
  kill -0 "$vite" 2>/dev/null || { tail -25 "$out/vite.log"; exit 60; }
  sleep 2
done
lsof -nP -a -p "$vite" -iTCP:6280 -sTCP:LISTEN >/dev/null 2>&1 || exit 60
repo tools exec --light bun -- "$ticket/xlsx-window-model-journey.ts" en de --url=http://127.0.0.1:6280/ 2>&1 | tee "$out/browser.log"
