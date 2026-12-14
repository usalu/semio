#!/usr/bin/env bash
# Usage: run.sh <name> <config> [vitest filter...]  one capacity request; env MEMORY LIMIT LEVEL; results in ../🗑️generated/sonnet-engine-3d/<name>.{log,json}
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../../../../.." && pwd)"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
F="$HERE/../🗑️generated/sonnet-engine-3d"; mkdir -p "$F"
name=$1; config=$2; shift 2
export PLAYWRIGHT_BROWSERS_PATH="$ROOT/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright"
RT="${RUNTIME:-$BUN}"; if [ -n "${POLICY_DIR:-}" ]; then export SEMIO_VITEST_POLICY="$($BUN "$HERE/policy.ts" "$ROOT/$POLICY_DIR")"; fi
cd "$ROOT" && SEMIO_TEST_LEVEL=${LEVEL:-long} SEMIO_LANGUAGE=en repo capacity run --memory=${MEMORY:-2400} -- timeout ${LIMIT:-7200} "$RT" ${RT_FLAGS:-} node_modules/vitest/vitest.mjs run --configLoader native --maxWorkers=1 --reporter=default --reporter=json --outputFile.json="$F/$name.json" --config "$config" "$@" --testTimeout=3600000 --hookTimeout=3600000 > "$F/$name.log" 2>&1
code=$?
echo "$name exit $code $(python3 -c "import json,sys;d=json.load(open(sys.argv[1]));print(d['numPassedTests'],'passed',d['numFailedTests'],'failed',d['numPendingTests'],'skipped',d['numTotalTestSuites'],'suites')" "$F/$name.json" 2>/dev/null || echo 'no json')" | tee -a "$F/summary.txt"
