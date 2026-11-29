#!/bin/sh
# Retries the interaction crate tests until a peer's in-flight framework edit compiles (max 6 tries).
T="$1"; cd "$2"
for n in 1 2 3 4 5 6; do
  cargo test -j 3 -p semio-s-artifact-cad-cad-interaction --lib > "$T/🗑️generated/interactions-loop-$n.log" 2>&1
  grep -q "test result" "$T/🗑️generated/interactions-loop-$n.log" && { cp "$T/🗑️generated/interactions-loop-$n.log" "$T/🗑️generated/interactions-final.log"; exit 0; }
  sleep 120
done
