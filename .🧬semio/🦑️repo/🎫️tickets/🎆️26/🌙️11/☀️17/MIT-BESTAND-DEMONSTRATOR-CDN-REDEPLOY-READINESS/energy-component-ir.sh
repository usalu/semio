#!/usr/bin/env bash
cd "$(dirname "$0")/../../../../../../.." || exit 1
G="$(cd "$(dirname "$0")" && pwd)/🗑️generated"; L="$G/ec-ir.log"
SEMIO_LANGUAGE=en repo cargo --configuration=prototype --store=shared --parallelism=2 -- rustc --locked --offline --lib --target wasm32-wasip2 -p semio-hub-energy-component -- --emit=llvm-ir > "$L" 2>&1
echo "exit=$?" >> "$L"
