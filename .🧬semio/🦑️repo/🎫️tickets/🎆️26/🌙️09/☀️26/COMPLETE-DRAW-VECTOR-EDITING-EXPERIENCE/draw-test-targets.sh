#!/bin/sh
# 🧪️ Applies the prepared draw test-target edits and compiles the test targets of the draw packages with one job; run only while no other build of ours runs.
cd /Users/ueli/Documents/semio || exit 1
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE"
log="$ticket/🗑️generated/${1:-test-targets-1.log}"
if python3 -I "$ticket/🧪️apply-test-target-edits.py" --check >"$log" 2>&1; then
  python3 -I "$ticket/🧪️apply-test-target-edits.py" >>"$log" 2>&1 || exit 1
else
  echo "test-target edits not applied (see above)" >>"$log"
fi
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --keep-going --tests -p "semio-s-artifact-draw-*" --manifest-path "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml" >>"$log" 2>&1
status=$?
echo "EXIT=$status" >>"$log"
exit $status
