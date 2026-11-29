#!/usr/bin/env bash
# Usage: run-3d-suites.sh <suite>...   one capacity request per staffage 3D suite (vitest, one worker), results in 🗑️generated/suites/<suite>.{log,json}
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../../../.." && pwd)"
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun 2>/dev/null | head -1)"
F="$HERE/🗑️generated/suites"; mkdir -p "$F"
for suite in "$@"; do
  started=$(date +%s)
  (cd "$ROOT" && repo capacity run --memory=${MEMORY:-2400} -- timeout ${LIMIT:-3600} "$BUN" node_modules/vitest/vitest.mjs run --configLoader native --maxWorkers=1 --reporter=default --reporter=json --outputFile.json="$F/$suite.json" --config "$S/🧪️tests/🎚️config/🟦️.ts" "/$suite/" --testTimeout=3600000 --hookTimeout=3600000) > "$F/$suite.log" 2>&1
  code=$?
  counts="$(python3 -c "import json,sys;d=json.load(open(sys.argv[1]));print(d['numPassedTests'],'passed',d['numFailedTests'],'failed',d['numPendingTests'],'skipped')" "$F/$suite.json" 2>/dev/null || echo "no json")"
  echo "$suite exit $code $counts seconds $(( $(date +%s) - started ))" | tee -a "$F/summary.txt"
done
