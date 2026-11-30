#!/bin/bash
# usage: nested-par2.sh <dir> <name> <tag> [cargo test args after --]
T="$(cd "$(dirname "$0")" && pwd)"
N="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
G="$T/🗑️generated/nested-par/$2"; mkdir -p "$G"; rm -f "$G/$3.rc"
cd "$N/$1" || exit 99
TAG=$3; shift 3
repo capacity run --memory=2600 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --offline --locked --workspace --no-fail-fast --all-targets "$@" >"$G/$TAG.out" 2>"$G/$TAG.err"
echo $? >"$G/$TAG.rc"
