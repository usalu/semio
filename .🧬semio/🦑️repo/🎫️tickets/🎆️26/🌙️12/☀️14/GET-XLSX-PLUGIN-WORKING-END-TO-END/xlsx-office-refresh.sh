#!/bin/zsh
set -euo pipefail

ticket=${0:A:h}
root=${ticket%%/.🧬semio/*}
prior="$root/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR"
output="$ticket/🗑️generated/pane"
artifact=$1
cd "$root"
mkdir -p "$output"

export SEMIO_NATIVE_TRANSPILE_BIN=${SEMIO_NATIVE_TRANSPILE_BIN:-$HOME/Library/Caches/semio/x/b/p/m/browser/prototype/tools/native-transpile/darwin/semio-native-transpile}
export SEMIO_NATIVE_COMPONENT_CATALOG="$output/office-refresh-catalog.$$.json"
export SEMIO_PLUGIN_CATALOG="$root/.cache/b/p/m/browser/prototype/sessions/stdio-xlsx"
export SEMIO_HOST_CAPACITY=off
export SEMIO_XLSX_TEST_LOW_MEMORY=1
export S_DATA_DIR="$ticket/🗑️generated/f"
export XLSX_MATRIX_OUTPUT="$ticket/🗑️generated/browser-matrix-refreshed"
export XLSX_BROWSER_RETRY_FILE="$output/retry-office-refresh"
export XLSX_BROWSER_REBUILD_FILE="$output/rebuild-office-refresh"

repo tools exec --light bun -- "$ticket/pane-session.ts" "$SEMIO_NATIVE_COMPONENT_CATALOG"
receipt="$root/.cache/b/p/m/browser/prototype/modules/💼️stdio-office/🧾️receipt.json"
digest=$(shasum -a 256 "$artifact" | cut -d' ' -f1)
publication="$output/office-publication.lock"
for probe in {1..120}; do
  if mkdir "$publication" 2>/dev/null; then
    trap 'rmdir "$publication"' EXIT
    if ! jq -e --arg digest "$digest" '.wasmSha256 == $digest' "$receipt" >/dev/null 2>&1; then
      repo tools exec --light bun -- "$prior/claude-pane-publish.ts" stdio-office "$artifact"
    fi
    rmdir "$publication"
    trap - EXIT
    break
  fi
  sleep 2
done
jq -e --arg digest "$digest" '.wasmSha256 == $digest' "$receipt" >/dev/null
[[ ${XLSX_OFFICE_PUBLISH_ONLY:-0} != 1 ]] || exit 0
repo tools exec --light bun -- "$ticket/pane-session.ts"
repo tools exec --light bun -- "$prior/claude-pane-activate.ts"
status_code=0
zsh "$ticket/xlsx-pane-journeys.sh" || status_code=$?
if (( status_code == 76 )); then
  rm "$XLSX_BROWSER_REBUILD_FILE"
  exec zsh "$ticket/native-components.sh"
fi
exit "$status_code"
