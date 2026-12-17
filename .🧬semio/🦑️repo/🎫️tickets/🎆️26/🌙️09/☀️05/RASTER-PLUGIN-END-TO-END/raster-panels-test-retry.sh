#!/usr/bin/env bash
cd "$(git rev-parse --show-toplevel)" || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated"
for n in 5 6 7 8 9 10 11 12; do
  while pgrep -x cargo >/dev/null; do sleep 15; done
  repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-raster-raster-editor-panels --manifest-path "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/📦️packages/🦀️rust/Cargo.toml" > "$T/inspector-panels-test-$n.log" 2>&1
  code=$?
  grep -aq "test result" "$T/inspector-panels-test-$n.log" && { echo "final $n $code"; exit $code; }
done
echo gaveup
