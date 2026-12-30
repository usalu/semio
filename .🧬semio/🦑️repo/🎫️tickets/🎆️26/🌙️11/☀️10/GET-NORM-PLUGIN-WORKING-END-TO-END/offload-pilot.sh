#!/bin/sh
# 🛰️ Compiles the EN 1995 units that local memory refused on the fleet, without running a test; no sync, the frozen tree is only read.
set -eu
manifest=$(ls -d "$HOME/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/"*en1995/Cargo.toml)
export SEMIO_OFFLOAD=distribute
exec repo capacity run --memory=1700 --cpu=4 -- repo cargo --store=shared --configuration=prototype --parallelism=12 --language=en -- test --no-run --locked --manifest-path "$manifest" -p semio-s-artifact-norm-en1995-viewer -p semio-s-artifact-norm-en1995-editor -p semio-s-artifact-norm-en1995-mutations
