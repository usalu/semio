#!/bin/bash
cd /Users/ueli/Documents/semio
G="$1"
unset SEMIO_AGENT_SESSION; export SEMIO_OFFLOAD=distribute
echo "DISK OK $(df -g / | awk 'NR==2{print $4}') GiB" > "$G/pipeline3.log"
repo capacity run --memory=2048 --cpu=1 -- repo land check "$G/stage" > "$G/land7.log" 2>&1; rc=$?; echo "land check EXIT $rc" >> "$G/pipeline3.log"; [ $rc = 0 ] || exit 1
repo land "$G/stage" > "$G/land8.log" 2>&1; rc=$?; echo "land EXIT $rc" >> "$G/pipeline3.log"; [ $rc = 0 ] || exit 1
S="./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/📜️script.ts"
repo run repo-schema-commands:schema-generate > "$G/gen.log" 2>&1; echo "generate EXIT $?" >> "$G/pipeline3.log"
repo run repo-schema-commands:schema-docs > "$G/docs.log" 2>&1; echo "docs EXIT $?" >> "$G/pipeline3.log"
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-norm-vdi3805-editor > "$G/editor.log" 2>&1; echo "editor EXIT $?" >> "$G/pipeline3.log"
