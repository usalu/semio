#!/bin/sh
# 🔤️ One build slot of the expression language: check, then test.
cd /Users/ueli/Documents/semio || exit 1
export SEMIO_LANGUAGE=en
manifest="✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.toml"
for command in check test; do
  echo "=== $command"
  repo cargo --store=shared --configuration=prototype --parallelism=3 -- "$command" --manifest-path "$manifest" -p semio-s-trinity-rewriting-expression --all-targets || exit 1
done
