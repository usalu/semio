#!/usr/bin/env bash
cd "$(git rev-parse --show-toplevel)" || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated"
export SEMIO_COMPILER_PARALLELISM=1 SEMIO_LANGUAGE=en RUST_BACKTRACE=1
repo capacity run --memory=2600 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --no-fail-fast --offline --locked --manifest-path "✏️s/🔌️plugins/📕️norm/Cargo.toml" -p semio-s-plugin-norm-inspector-forms --lib > "$G/forms-all.out" 2> "$G/forms-all.err"
echo "forms-all rc=$?" >> "$G/forms.status"
