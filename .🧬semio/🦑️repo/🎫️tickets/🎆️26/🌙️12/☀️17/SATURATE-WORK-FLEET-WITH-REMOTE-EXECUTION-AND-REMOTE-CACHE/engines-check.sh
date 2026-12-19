#!/bin/bash
cd /Users/ueli/Documents/semio
G="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/🗑️generated/lock"
P="$PWD/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.toml"
PE="$PWD/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📦️packages/🦀️rust/Cargo.toml"
D="$PWD/✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/Cargo.toml"
run() { name=$1; shift; for try in 1 2 3 4 5 6 7 8; do env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo cargo --store=shared --configuration=prototype -- "$@" --message-format short > "$G/$name.txt" 2>&1; rc=$?; [ $rc = 0 ] && break; grep -q "^error\[E\|^error: .*could not compile.*\|error: aborting" "$G/$name.txt" && ! grep -q "admission-tempfail" "$G/$name.txt" && break; done; echo "$name $rc after $try"; }
run flow-native check -p semio-os-flow -p semio-framework-artifact-flow-flow &
wait; run flow-wasm check --target wasm32-unknown-unknown -p semio-os-flow-drawing -p semio-os-flow -p semio-framework-artifact-flow-flow &
run puzzle-native check --manifest-path "$PE" &
run puzzle-wasm check --manifest-path "$PE" --target wasm32-unknown-unknown &
wait; run draw-wasip2 check --manifest-path "$D" --target wasm32-wasip2 &
wait
echo ALLDONE
