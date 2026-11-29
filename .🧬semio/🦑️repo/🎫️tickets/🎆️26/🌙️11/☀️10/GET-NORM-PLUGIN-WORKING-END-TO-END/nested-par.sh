#!/bin/bash
# usage: nested-par.sh <dir> <name> [--no-run]
T="$(cd "$(dirname "$0")" && pwd)"
N="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
G="$T/🗑️generated/nested-par/$2"; mkdir -p "$G"
cd "$N/$1" || exit 99
repo capacity run --memory=2600 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --offline --locked --workspace --no-fail-fast --all-targets $3 >"$G/run.out" 2>"$G/run.err"
echo $? >"$G/run.rc"
