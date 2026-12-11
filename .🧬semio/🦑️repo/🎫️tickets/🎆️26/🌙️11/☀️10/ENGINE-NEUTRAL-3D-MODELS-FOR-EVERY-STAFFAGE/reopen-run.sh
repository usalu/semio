#!/usr/bin/env bash
# Usage: reopen-run.sh <name> <config> [vitest filter...]  one capacity request, results in 🗑️generated/reopen/<name>.{log,json}
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../../../../../.." && pwd)"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
F="$HERE/🗑️generated/reopen"; mkdir -p "$F"
name=$1; config=$2; shift 2
cd "$ROOT" && repo capacity run --memory=${MEMORY:-2400} -- timeout ${LIMIT:-3600} "$BUN" node_modules/vitest/vitest.mjs run --configLoader native --maxWorkers=1 --reporter=default --reporter=json --outputFile.json="$F/$name.json" --config "$config" "$@" --testTimeout=600000 --hookTimeout=600000 > "$F/$name.log" 2>&1
echo "$name exit $?" >> "$F/summary.txt"
