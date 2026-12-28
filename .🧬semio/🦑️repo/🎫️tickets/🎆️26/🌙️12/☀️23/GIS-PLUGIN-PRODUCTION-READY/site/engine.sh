#!/bin/sh
# 🕸️ Links the browser engines (surface, node graph) in the frozen copy. Usage: engine.sh
here="$(cd "$(dirname "$0")" && pwd)"; out="$here/../🗑️generated/site"; cd "$here" || exit 1
for row in ${1:-semio-framework-surface-component:🧰️framework/Cargo.toml semio-os-node-graph-component:Cargo.toml}; do
  package="${row%%:*}"
  sh plain-cargo.sh build --release --keep-going --config "$HOME/.g/engine.toml" -p "$package" --target wasm32-unknown-unknown --manifest-path "${row#*:}" > "$out/build-$package.log" 2>&1
  echo "$package $?" >> "$out/status.txt"
done
