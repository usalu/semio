#!/usr/bin/env bash
# Usage: run.sh <script.ts> [args]   one script of this folder with the pinned bun under one capacity request (MEMORY in MB, default 1200); capacity chatter is left out
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
s="$1"; shift
repo capacity run --memory="${MEMORY:-1200}" -- timeout "${LIMIT:-1800}" "$BUN" "$HERE/$s" "$@" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Lauf'
