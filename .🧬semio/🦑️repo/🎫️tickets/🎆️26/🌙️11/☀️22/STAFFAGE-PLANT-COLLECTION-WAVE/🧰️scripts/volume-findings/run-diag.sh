#!/usr/bin/env bash
# Usage: run-diag.sh <label> <slug|--file json> <coarse> <fine> [cellMm]   one capacity request; text in 🗑️generated/volume-findings/<label>.txt
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$HERE/../.."
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"; label="$1"; shift
repo capacity run --memory=${MEMORY:-1500} -- timeout ${LIMIT:-900} "$BUN" "$HERE/diag.ts" "$@" > "$K/🗑️generated/volume-findings/$label.txt" 2> "$K/🗑️generated/volume-findings/$label.err"
