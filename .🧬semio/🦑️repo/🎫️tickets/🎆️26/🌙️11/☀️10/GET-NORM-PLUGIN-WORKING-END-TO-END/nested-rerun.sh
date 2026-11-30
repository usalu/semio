#!/bin/bash
# usage: nested-rerun.sh <family> <tag> [cargo test args]; full workspace test plus a failure digest
T="$(cd "$(dirname "$0")" && pwd)"
N="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
F=$1; TAG=$2; shift 2
G="$T/🗑️generated/nested-par/$F"; mkdir -p "$G"
cd "$(ls -d "$N"/*"$F" | head -1)" || exit 99
SEMIO_HOST_CAPACITY_PRIORITY=batch repo capacity run --memory=2600 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --offline --locked --workspace --no-fail-fast --all-targets "$@" >"$G/$TAG.out" 2>"$G/$TAG.err"
rc=$?; echo $rc >"$G/$TAG.rc"; echo "$F $TAG rc=$rc ok=$(grep -c '^test result: ok' "$G/$TAG.out")"
grep -A10 "targets failed" "$G/$TAG.err"; grep -E "^error" -A2 "$G/$TAG.err" | grep -E "^error|-->" | head -20; grep -E "FAILED|panicked" "$G/$TAG.out" | head -30
