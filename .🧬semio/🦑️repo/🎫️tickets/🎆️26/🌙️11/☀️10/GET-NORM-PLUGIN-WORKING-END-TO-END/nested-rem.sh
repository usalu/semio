#!/bin/bash
# usage: nested-rem.sh <dir-under-norm> <name> <tag> [extra cargo args after test flags]
T="$(cd "$(dirname "$0")" && pwd)"
N="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm"
G="$T/🗑️generated/nested-par/$2"; mkdir -p "$G"
cd "$N/$1" || exit 99
repo capacity run --memory=2600 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --offline --locked --workspace --no-fail-fast --all-targets ${@:4} >"$G/$3.out" 2>"$G/$3.err"
echo $? >"$G/$3.rc"
