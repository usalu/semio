#!/bin/bash
# ⏳️ Runs precheck-crates.sh only once the capacity gate has 2.5 GB spare and no seal of ours runs, so it never gets ahead of another build.
# Usage: precheck-when-spare.sh <precheck-crates.sh arguments>
ticket="$(cd "$(dirname "$0")" && pwd)"; root="$(cd "$ticket/../../../../../../.." && pwd)"
while true; do
  spare="$(cd "$root" && repo capacity status 2>/dev/null | head -1 | sed -nE 's/.*, (-?[0-9]+) MB spare.*/\1/p')"
  [ "${spare:-0}" -ge "${SPARE:-2560}" ] && ! pgrep -f 'interim-reseal\.sh' > /dev/null && break
  sleep 30
done
echo "started $(date +%T), spare $spare MB"
bash "$ticket/precheck-crates.sh" "$@"; status=$?
echo "finished $(date +%T), exit $status"
