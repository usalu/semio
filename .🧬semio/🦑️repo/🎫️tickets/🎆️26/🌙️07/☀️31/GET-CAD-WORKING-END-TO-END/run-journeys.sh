#!/bin/sh
# 🧭️ Runs the four cad journeys one after another against the host on 6020, one log per journey and language set under 🗑️generated/all-journeys, summary in summary.txt.
# Usage: LANGS="en de" run-journeys.sh
# @see ./journey-kit.ts
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); cd "$here/../../../../../../.."
out="$here/🗑️generated/all-journeys"; mkdir -p "$out"; : > "$out/summary.txt"
BUN=$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
for name in cad-journey cad-journey-editing cad-journey-history cad-journey-io; do
  JOURNEY=${name#cad-} timeout 1500 "$BUN" "$here/$name.ts" ${LANGS:-en de} > "$out/$name.txt" 2>&1; echo "$name exit $?" >> "$out/summary.txt"
  cp "$here/🗑️generated/journey/$name.json" "$out/$name.json" 2>/dev/null
done
echo done >> "$out/summary.txt"
