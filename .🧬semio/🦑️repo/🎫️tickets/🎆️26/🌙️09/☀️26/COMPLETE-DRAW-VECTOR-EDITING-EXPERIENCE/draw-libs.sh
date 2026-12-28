#!/bin/sh
# 🖍️ Host check of the draw libraries with one job; run only while no other build of ours runs.
cd /Users/ueli/Documents/semio || exit 1
log=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🗑️generated/${1:-libs-1.log}"
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=${2:-3} -- check --keep-going --message-format=short --lib -p "semio-s-artifact-draw-*" --manifest-path "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml" >"$log" 2>&1
status=$?
echo "EXIT=$status" >>"$log"
exit $status
