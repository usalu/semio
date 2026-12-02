#!/bin/sh
# 🧭️ Runs the CAD journeys one after another against the host on 6020, one log per journey and language set under 🗑️generated/all-journeys, summary in summary.txt.
# Usage: LANGS="en de" run-journeys.sh
# @see ./journey-kit.ts
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); cd "$here/../../../../../../.."
out=${CAD_JOURNEY_OUTPUT:-"$here/🗑️generated/all-journeys"}; mkdir -p "$out"; : > "$out/summary.txt"
BUN=$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
failures=0
for name in ${CAD_JOURNEY_CASES:-cad-journey cad-journey-editing cad-journey-history cad-journey-viewer cad-journey-io}; do
  report="$here/🗑️generated/journey/$name.json"
  rm -f "$report" "$out/$name.json" || exit 1
  JOURNEY=${name#cad-} timeout 1500 "$BUN" "$here/$name.ts" ${LANGS:-en de} > "$out/$name.txt" 2>&1
  status=$?
  if [ -f "$report" ]; then
    cp "$report" "$out/$name.json" || status=1
  elif [ "$status" -eq 0 ]; then
    status=1
  fi
  echo "$name exit $status" >> "$out/summary.txt"
  if [ "$status" -ne 0 ]; then failures=$((failures + 1)); fi
done
echo done >> "$out/summary.txt"
test "$failures" -eq 0
