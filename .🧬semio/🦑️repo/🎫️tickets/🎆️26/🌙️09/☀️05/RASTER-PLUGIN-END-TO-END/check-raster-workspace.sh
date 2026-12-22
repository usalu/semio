#!/usr/bin/env bash
cd "$(dirname "$0")/../../../../../../.." || exit 2
repo capacity run --memory=4096 --cpu=6 -- repo cargo --store=shared --configuration=prototype --parallelism=6 -- check --workspace --all-targets --keep-going --manifest-path "$PWD/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"
echo "end rc=$?"
