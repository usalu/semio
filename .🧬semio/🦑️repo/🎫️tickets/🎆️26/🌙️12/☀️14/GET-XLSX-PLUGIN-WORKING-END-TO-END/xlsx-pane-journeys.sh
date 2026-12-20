#!/bin/zsh
set -euo pipefail

ticket=${0:A:h}
root=${ticket%%/.🧬semio/*}
prior="$root/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR"
output="$ticket/🗑️generated/pane"
port=${PORT:-6272}
url="http://127.0.0.1:$port/"
cd "$root"
mkdir -p "$output"

export SEMIO_PLUGIN_CATALOG="$root/.cache/b/p/m/browser/prototype/sessions/stdio-xlsx"
export S_DATA_DIR=${S_DATA_DIR:-$ticket/🗑️generated/d}
mkdir -p "$S_DATA_DIR"
export XLSX_ORACLE_PYTHON=${XLSX_ORACLE_PYTHON:-$root/.venv/bin/python}
export XLSX_CONSOLE_LOG="$output/reserved-browser-console.log"
bash "$prior/claude-fulls-serve.sh" stdio-xlsx "$port" >"$output/reserved-vite.log" 2>&1 &
vite=$!
trap 'kill "$vite" 2>/dev/null || true' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

for probe in {1..120}; do
  if lsof -nP -a -p "$vite" -iTCP:"$port" -sTCP:LISTEN >/dev/null 2>&1; then
    print -r -- "Vite listening on $url"
    break
  fi
  kill -0 "$vite" 2>/dev/null || { tail -25 "$output/reserved-vite.log"; exit 60; }
  sleep 2
done
lsof -nP -a -p "$vite" -iTCP:"$port" -sTCP:LISTEN >/dev/null 2>&1 || exit 60

journeys() {
  mkdir -p "$ticket/🗑️generated/wide-strings" || return
  repo tools exec --light bun -- "$prior/e2e-fixture.ts" "$ticket/🗑️generated/wide-strings/accepted-budget.xlsx" || return
  repo tools exec --light uv -- run --with openpyxl==3.1.5 python "$ticket/wide-strings-fixture.py" || return
  repo tools exec --light bun -- "$ticket/wide-strings-browser.ts" "$url" small 2>&1 | tee -a "$output/small-strings-browser.log" || return
  repo tools exec --light bun -- "$ticket/wide-strings-browser.ts" "$url" 2>&1 | tee -a "$output/wide-strings-browser.log" || return
  repo tools exec --light bun -- "$ticket/xlsx-window-model-journey.ts" en de "--url=$url" 2>&1 | tee -a "$output/reserved-window-model.log" || return
  zsh "$ticket/xlsx-browser-matrix.sh" "$url" || return
}

retry=${XLSX_BROWSER_RETRY_FILE:-}
rebuild=${XLSX_BROWSER_REBUILD_FILE:-}
until journeys; do
  [[ -n $retry ]] || exit 70
  print -r -- "Keeping Vite available after the failed journey."
  for probe in {1..120}; do
    [[ -n $rebuild && -f $rebuild ]] && exit 76
    [[ -f $retry ]] && break
    kill -0 "$vite" 2>/dev/null || exit 60
    sleep 5
  done
  [[ -f $retry ]] || exit 70
  rm "$retry"
done
