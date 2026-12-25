#!/bin/sh
# 🧱️ One build slot of the rule schema: checks the crates in dependency order, stops at the first failure, then tests those that compile.
T="$(cd "$(dirname "$0")/.." && pwd)"
cd /Users/ueli/Documents/semio || exit 1
R="✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting"
export SEMIO_LANGUAGE=en
cargo_run() { repo cargo --store=shared --configuration=prototype --parallelism=3 -- "$@"; }
passed=""
for crate in model layout inferences schema mut-any operations; do
  echo "=== check $crate"
  if cargo_run check --manifest-path "$R/Cargo.toml" -p "semio-s-artifact-trinity-rewriting-$crate"; then
    passed="$passed $crate"
    printf -- '- `%s` compiles (%s).\n' "semio-s-artifact-trinity-rewriting-$crate" "$(date '+%H:%M')" >> "$T/notes.md"
  else
    echo "=== FAILED check $crate"
    break
  fi
done
packages=""
for crate in $passed; do packages="$packages -p semio-s-artifact-trinity-rewriting-$crate"; done
if [ -n "$packages" ]; then
  echo "=== test$passed"
  cargo_run test --manifest-path "$R/Cargo.toml" --no-fail-fast $packages
fi
