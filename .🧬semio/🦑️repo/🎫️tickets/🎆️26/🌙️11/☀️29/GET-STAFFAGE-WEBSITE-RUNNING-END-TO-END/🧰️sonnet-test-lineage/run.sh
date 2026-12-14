#!/usr/bin/env bash
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"; ROOT="$(cd "$HERE/../../../../../../../.." && pwd)"
N="$1"; M="$2"; TO="$3"; CWD="$4"; shift 5
mkdir -p "$HERE/../🗑️generated/sonnet-test-lineage"
cd "$ROOT/$CWD"
repo capacity run --memory="$M" -- timeout "$TO" "$@" >"$HERE/../🗑️generated/sonnet-test-lineage/$N.log" 2>&1
echo "exit $?" >>"$HERE/../🗑️generated/sonnet-test-lineage/$N.log"
