#!/usr/bin/env bash
cd "$(git rev-parse --show-toplevel)" || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated"
export SEMIO_COMPILER_PARALLELISM=1 SEMIO_LANGUAGE=en RUST_BACKTRACE=1
repo capacity run --memory=2600 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --workspace --no-fail-fast --offline --locked --manifest-path "✏️s/🔌️plugins/📕️norm/Cargo.toml" > "$G/ws-all.out" 2> "$G/ws-all.err"
echo "ws-all rc=$?" >> "$G/ws.status"
