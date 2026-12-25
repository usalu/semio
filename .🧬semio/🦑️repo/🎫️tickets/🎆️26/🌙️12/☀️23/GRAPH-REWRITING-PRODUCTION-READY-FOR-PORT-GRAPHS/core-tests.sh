#!/bin/sh
# 🧪️ One build slot: tests of the engine and the expression language. Run through one-cargo.sh from the repository root.
export SEMIO_LANGUAGE=en
T="$(cd "$(dirname "$0")" && pwd)"
manifest="✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.toml"
for crate in semio-s-trinity-port-graph-rewriting semio-s-trinity-rewriting-expression; do
  log="$T/🗑️generated/test-$crate.log"
  repo cargo --store=shared --configuration=prototype --parallelism=3 -- test -j 3 --no-fail-fast --manifest-path "$manifest" -p "$crate" > "$log" 2>&1
  echo "== $crate exit $? $(date +%T)"
  grep -aE '^error|^test result|^test .*FAILED|panicked at' "$log" | sort | uniq -c | sort -rn | head -40 | cut -c1-260
done
