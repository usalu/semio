#!/bin/sh
# usage: native-failures.sh <crate> [filter...]; runs one PDF native test package under the repo cargo gate
cd /Users/ueli/Documents/semio
export CARGO_BUILD_JOBS=2 RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1
crate="$1"; shift
exec repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml" -p "semio-s-artifact-stdio-pdf-$crate" -- "$@" --nocapture
