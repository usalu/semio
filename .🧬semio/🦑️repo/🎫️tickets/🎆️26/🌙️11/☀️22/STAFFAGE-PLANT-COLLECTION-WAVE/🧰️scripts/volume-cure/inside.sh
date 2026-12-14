#!/usr/bin/env bash
# Usage: inside.sh "<[VAR=value...] ./script.sh args>"...   several command lines of this folder one after the other under one capacity request (MEMORY in MB, default 1000) instead of one request each, for a host where every request waits long; each line runs with INSIDE=1, so the scripts ask for no request of their own
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-1000}" -- "$0" "$@"; fi
cd "$HERE"
for line in "$@"; do echo "== $(date +%H:%M:%S) $line"; env INSIDE=1 $line; done
echo "== $(date +%H:%M:%S) INSIDE DONE"
