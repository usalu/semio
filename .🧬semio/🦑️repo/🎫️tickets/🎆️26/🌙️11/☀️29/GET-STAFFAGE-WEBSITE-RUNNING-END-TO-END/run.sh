#!/usr/bin/env bash
# Native runner under a capacity grant. Usage: run.sh <name> <memoryMB> <timeoutS> -- <cmd...>; logs to 🗑️generated/<name>.log
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"; ROOT="$(cd "$HERE/../../../../../.." && pwd)"
N="$1"; M="$2"; TO="$3"; shift 4
cd "$ROOT"
repo capacity run --memory="$M" -- timeout "$TO" "$@" >"$HERE/🗑️generated/$N.log" 2>&1
echo "exit $?" >>"$HERE/🗑️generated/$N.log"
