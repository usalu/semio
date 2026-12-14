#!/usr/bin/env bash
# Usage: crowns-all.sh <plant>...   the typified candidates of the named plants (cure.sh with ONLY=typify, one after the other) in one capacity request (MEMORY in MB, default 1200); report lines in 🗑️generated/volume-cure/crowns.txt
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-1200}" -- "$0" "$@"; fi
for plant in "$@"; do ONLY=typify INSIDE=1 "$HERE/cure.sh" "$plant" || echo "$plant FAILED"; done
