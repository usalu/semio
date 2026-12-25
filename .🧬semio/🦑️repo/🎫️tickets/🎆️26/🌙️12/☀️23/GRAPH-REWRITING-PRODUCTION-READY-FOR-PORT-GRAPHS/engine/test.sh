#!/bin/sh
# 🧪️ Tests the engine crate and, if it passes, benchmarks it, both in one slot of the machine-wide build lock.
cd "$(dirname "$0")/../../../../../../../.." || exit 1
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/GRAPH-REWRITING-PRODUCTION-READY-FOR-PORT-GRAPHS"
if [ "$1" != locked ]; then
  exec sh "$ticket/one-cargo.sh" sh "$ticket/engine/test.sh" locked "$@"
fi
manifest="✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.toml"
export SEMIO_LANGUAGE=en
for command in test bench; do
  log="$ticket/🗑️generated/engine/$command.log"
  repo cargo --store=shared --configuration=prototype --parallelism=3 -- "$command" -j 3 --manifest-path "$manifest" -p semio-s-trinity-port-graph-rewriting > "$log" 2>&1
  status=$?
  echo "exit $status" >> "$log"
  [ "$status" -eq 0 ] || exit "$status"
done
