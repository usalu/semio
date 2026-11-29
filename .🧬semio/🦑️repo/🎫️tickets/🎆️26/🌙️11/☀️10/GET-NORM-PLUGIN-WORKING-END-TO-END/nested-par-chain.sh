#!/bin/bash
# usage: nested-par-chain.sh <dir> <name> ; builds with --no-run then runs full tests
T="$(cd "$(dirname "$0")" && pwd)"
N="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
G="$T/🗑️generated/nested-par/$2"; mkdir -p "$G"
cd "$N/$1" || exit 99
R="repo capacity run --memory=2600 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --offline --locked --workspace --no-fail-fast --all-targets"
$R --no-run >"$G/build.out" 2>"$G/build.err"; rc=$?; echo $rc >"$G/build.rc"
[ $rc -eq 0 ] || exit $rc
$R >"$G/test.out" 2>"$G/test.err"; echo $? >"$G/test.rc"
