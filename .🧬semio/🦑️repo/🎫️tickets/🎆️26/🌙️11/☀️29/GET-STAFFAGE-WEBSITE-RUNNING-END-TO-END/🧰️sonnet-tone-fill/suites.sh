#!/bin/sh
# runs the dependent suites one file per call so a failure names its file
cd "$(dirname "$0")/../../../../../../.." || exit 1
S="🎓️teaching/🏛️architecture/🧍️staffage"
for f in "🧪️tests/🎭️style-scales/🟦️.ts" "🧪️tests/🎭️style-schema/🟦️.ts" "🧪️tests/🎭️style-volumes/🟦️.ts" "🧪️tests/📕️pdf-reopen/🟦️.ts" "🧪️tests/📑️multiview-sheet/🟦️.ts" "🧪️tests/🧊️axonometric-exports/🟦️.ts" "🧪️tests/🕳️fill-rule/🟦️.ts" "🧪️tests/🎭️cast-export/🟦️.ts" "🧪️tests/🚀️export-performance/🟦️.ts"; do
  echo "=== $f"
  repo test-file --json -- "$S/$f" 2>&1 | grep -E '"status"|"pass"|"fail"|parity failed|failed|error"' | head -12
done
