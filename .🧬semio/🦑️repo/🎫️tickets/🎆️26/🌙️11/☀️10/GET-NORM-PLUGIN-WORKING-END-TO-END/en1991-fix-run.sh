#!/bin/bash
# usage: en1991-fix-run.sh <tag> <package> <cargo test args...>; capacity-queued targeted test of one en1991 package
T="$(cd "$(dirname "$0")" && pwd)"
N="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
TAG=$1; PKG=$2; shift 2
G="$T/🗑️generated/en1991-fix"; mkdir -p "$G"
export CLAUDE_CODE_SESSION_ID="${CLAUDE_CODE_SESSION_ID%%-norm-*}-norm-en1991"
cd "$(ls -d "$N"/*en1991 | head -1)" || exit 99
for a in 1 2 3 4 5 6 7 8 9 10; do SEMIO_HOST_CAPACITY_PRIORITY=batch repo capacity run --memory=2600 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --offline --locked --no-fail-fast -p "$PKG" "$@" >"$G/$TAG.out" 2>"$G/$TAG.err"; rc=$?; [ $rc -eq 75 ] || grep -qaE "Export named .* not found|exceeds its source boundary|changed on the live tree|Bounded physical current reset|extern location for .* does not exist|Native Cargo owner preparation failed" "$G/$TAG.err" || break; sleep 180; done
echo $rc >"$G/$TAG.rc"
