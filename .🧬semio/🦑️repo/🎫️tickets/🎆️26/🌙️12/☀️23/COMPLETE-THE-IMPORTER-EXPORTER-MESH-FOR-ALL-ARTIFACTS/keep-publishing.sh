#!/bin/bash
# Every seven minutes, for at most the given number of hours: repairs plugin manifests after stale overwrites and makes the replica look at edits it never noticed. Usage: keep-publishing.sh [hours]. Coordinator only.
cd "$(dirname "$0")" && T="$PWD" && cd "$(git rev-parse --show-toplevel)" || exit 1
end=$(( $(date +%s) + ${1:-3} * 3600 ))
while [ "$(date +%s)" -lt "$end" ]; do
  date +%T
  python3 "$T/repair-manifests.py" | grep -vE '^(left:|nothing)$'
  python3 "$T/publish-backlog.py" --touch | grep -E "^touched|'published'"
  sleep 420
done
