#!/bin/sh
# (b) of the lane-wait ledger route: a holder is killed while its growth is queued; the booking must disappear.
# Isolated ledger in a temporary directory; the real host-capacity state is never touched.
set -u
work=$(mktemp -d "${TMPDIR:-/tmp}/semio-killed-holder.XXXXXX")
export SEMIO_HOST_CAPACITY_DIRECTORY="$work/ledger"
mkdir -p "$SEMIO_HOST_CAPACITY_DIRECTORY/warden"
# A warden started for this folder sees every process of the host against an empty ledger: it may only observe, and it ends with this script.
echo observe > "$SEMIO_HOST_CAPACITY_DIRECTORY/warden/mode"
endwarden() { pid=$(sed -n 's/.*"pid":\([0-9]*\).*/\1/p' "$SEMIO_HOST_CAPACITY_DIRECTORY/warden/lock.json" 2>/dev/null); [ -n "$pid" ] && ps eww -p "$pid" -o command= | grep -qF "$work/ledger" && kill -TERM "$pid"; }
trap endwarden EXIT
unset SEMIO_HOST_CAPACITY_GRANT SEMIO_HOST_CAPACITY_PLAN
waiting() { ls "$SEMIO_HOST_CAPACITY_DIRECTORY/queue" 2>/dev/null | grep -c . ; }
workers() { ps -axo command= | grep -c -- '[-]-hold-capacity-growth-v1 killedholder0001'; }
mkfifo "$work/in"
repo capacity run --memory=200 --language=en -- /bin/sh -c 'export SEMIO_HOST_CAPACITY_DIRECTORY="$1/ledger"; sleep 600 > "$1/in" & exec repo --hold-capacity-growth-v1 killedholder0001 13000 0 < "$1/in" > "$1/worker.out" 2>&1' asker "$work" > "$work/holder.out" 2>&1 &
holder=$!
i=0; while [ "$(waiting)" -eq 0 ] && [ $i -lt 120 ]; do sleep 0.5; i=$((i+1)); done
queued=$(waiting); echo "queued growths before the kill: $queued, workers: $(workers)"
kill -9 "$holder"
i=0; while { [ "$(waiting)" -ne 0 ] || [ "$(workers)" -ne 0 ]; } && [ $i -lt 120 ]; do sleep 0.5; i=$((i+1)); done
left=$(waiting); echo "queued growths after the kill: $left, workers: $(workers)"
if [ "$queued" -ge 1 ] && [ "$left" -eq 0 ] && [ "$(workers)" -eq 0 ]; then echo PASS; code=0; else echo FAIL; tail -5 "$work/holder.out" "$work/worker.out"; code=1; fi
ps -axo pid=,command= | grep -- "$work" | grep -v grep
endwarden
rm -rf "$work"
exit $code
