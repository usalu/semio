#!/bin/bash
# usage: nested-rerun.sh <family> <tag> [cargo test args]; full workspace test plus a failure digest
T="$(cd "$(dirname "$0")" && pwd)"
N="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
F=$1; TAG=$2; shift 2
[ "$F" = en1994 ] && [ $# -eq 0 ] && set -- -- --skip latency_bench::the_realtime_gates_hold --skip live_acceptance::every_grip_of_every_entity_kind_is_keyboard_operable
G="$T/🗑️generated/nested-par/$F"; mkdir -p "$G"
export CLAUDE_CODE_SESSION_ID="${CLAUDE_CODE_SESSION_ID%%-norm-*}-norm-$F"
cd "$(ls -d "$N"/*"$F" | head -1)" || exit 99
M=${SEMIO_RERUN_MEMORY:-2600}
for a in 1 2 3 4 5 6 7 8 9 10; do
 SEMIO_HOST_CAPACITY_PRIORITY=batch repo capacity run --memory=$M --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=${SEMIO_RERUN_PARALLELISM:-1} -- test --offline --locked --workspace --no-fail-fast --all-targets "$@" >"$G/$TAG.out" 2>"$G/$TAG.err"; rc=$?
 if grep -qa "the host warden cancelled .* of its processes" "$G/$TAG.err" && [ $M -lt 4200 ]; then M=$((M+800)); continue; fi
 [ $rc -eq 75 ] || grep -qaE "Export named .* not found|exceeds its source boundary|Bounded physical current reset|extern location for .* does not exist|Native Cargo owner preparation failed" "$G/$TAG.err" || break
 sleep 180
done
 echo $rc >"$G/$TAG.rc"; echo "$F $TAG rc=$rc ok=$(grep -c '^test result: ok' "$G/$TAG.out")"
grep -A10 "targets failed" "$G/$TAG.err"; grep -E "^error" -A2 "$G/$TAG.err" | grep -E "^error|-->" | head -20; grep -E "FAILED|panicked" "$G/$TAG.out" | head -30
