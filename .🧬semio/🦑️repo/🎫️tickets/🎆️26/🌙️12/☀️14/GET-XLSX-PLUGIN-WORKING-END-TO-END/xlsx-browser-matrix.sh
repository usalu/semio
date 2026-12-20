#!/bin/zsh
set -euo pipefail

ticket=${0:A:h}
root=${ticket%%/.🧬semio/*}
journey="$root/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR/e2e-worksheet-windows.ts"
output=${XLSX_MATRIX_OUTPUT:-$ticket/🗑️generated/browser-matrix}
url=${1:-http://127.0.0.1:6272/}
mode=("${@:2}")
mkdir -p "$output"

locales=(en de)
case ${XLSX_MATRIX_LOCALE:-} in
  en|de) locales=("$XLSX_MATRIX_LOCALE") ;;
  "") ;;
  *) exit 2 ;;
esac
failed=0
for locale in "${locales[@]}"; do
  for dialect in base strict transitional; do
    [[ -z ${XLSX_BROWSER_REBUILD_FILE:-} || ! -f $XLSX_BROWSER_REBUILD_FILE ]] || exit 76
    flags=()
    [[ $dialect == transitional ]] || flags+=("--$dialect")
    log="$output/$dialect-$locale.log"
    if XLSX_JOURNEY_OUTPUT_ROOT="$output" SEMIO_LANGUAGE="$locale" SEMIO_HOST_CAPACITY=off \
      repo tools exec --light bun -- "$journey" "$locale" "$url" "${flags[@]}" "${mode[@]}" > "$log" 2>&1; then
      print -r -- "$locale $dialect passed"
    else
      failed=1
      print -u2 -r -- "$locale $dialect failed ($log)"
    fi
  done
done
exit "$failed"
