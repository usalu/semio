#!/bin/sh
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated"
cd /Users/ueli/Documents/semio
export SEMIO_LANGUAGE=en RUST_MIN_STACK=67108864 CARGO_INCREMENTAL=0
while [ ! -f "$G/integ-build-3-done" ]; do sleep 20; done
k=0; while :; do repo cargo --store=shared --configuration=prototype --parallelism=4 -- test --manifest-path "🧰️framework/Cargo.toml" -p semio-framework-pixels -p semio-framework-job --features semio-framework-job/testkit > "$G/integ-build-4.log" 2>&1; c=$?; echo "EXIT $c" >> "$G/integ-build-4.log"; k=$((k+1)); [ $c = 75 ] && [ $k -lt 40 ] || break; sleep 90; done
