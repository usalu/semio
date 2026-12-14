#!/usr/bin/env bash
# Usage: worst.sh <slug> "<scale> <pose> <view>"...   worst.ts for several views in one capacity request (MEMORY in MB, default 1000; FILE=<asset document json> measures a candidate file)
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-1000}" --language=en -- "$0" "$@"; fi
slug="$1"; shift
for a in "$@"; do set -- $a; "$BUN" "$HERE/worst.ts" "$slug" "$1" "$2" "$3" ${FILE:+--file "$FILE"} 2>&1 | tail -12; done
