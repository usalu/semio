#!/bin/sh
# 🛰️ Checks the Forms artifact workspace on a fleet worker through `rust-run.sh fleet`, started right after the replica publishes its cut (the fleet accepts a cut of at most 30 s, a loaded replica publishes one every 30 to 45 s), and again only while the fleet could not be asked: fleet-check.sh <log-name> [worker|any] [attempts]
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../../../../../../.." && pwd); cd "$root" || exit 2
[ -n "$1" ] || { echo "fleet-check.sh <log-name> [worker|any] [attempts]" >&2; exit 2; }
log="$here/🗑️generated/rust/$1.log"; attempt=0; code=2
while [ $attempt -lt "${3:-10}" ]; do
  attempt=$((attempt+1)); seen=''
  while :; do
    wall=$(python3 -I -c 'import json;print(json.load(open(".cache/f/replica-cut.json"))["wallMs"])' 2>/dev/null)
    [ -n "$seen" ] && [ -n "$wall" ] && [ "$wall" != "$seen" ] && break
    seen=$wall; sleep 1
  done
  sh "$here/rust-run.sh" fleet "$1" "${2:-any}" > /dev/null 2>&1; code=$?
  echo "attempt $attempt exit $code $(date '+%H:%M:%S') $(grep -E 'no live replica cut|no worker could|^error' "$log" | head -1 | cut -c1-200)"
  [ $code = 0 ] && break
  grep -qE 'no live replica cut|Fleet observation exceeded|no worker could' "$log" || break
done
tail -c 3000 "$log"; exit $code
