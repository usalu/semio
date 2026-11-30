#!/bin/sh
# usage: wire-norm-tests-compile.sh <family-folder> <cargo -p args...>
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
fam="$1"; shift
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/$fam" || exit 1
repo capacity run --memory=2600 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --offline --locked "$@" --no-run > "$T/🗑️generated/wire-$fam.log" 2>&1
echo "exit $?" >> "$T/🗑️generated/wire-$fam.log"
