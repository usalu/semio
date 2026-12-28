#!/bin/sh
# 🖍️ Host check of the root draw crate alone with one job.
cd /Users/ueli/Documents/semio || exit 1
log=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🗑️generated/${1:-root-1.log}"
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --keep-going --message-format=short --lib -p semio-s-artifact-draw-drawing --manifest-path "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml" >"$log" 2>&1
status=$?
echo "EXIT=$status" >>"$log"
exit $status
