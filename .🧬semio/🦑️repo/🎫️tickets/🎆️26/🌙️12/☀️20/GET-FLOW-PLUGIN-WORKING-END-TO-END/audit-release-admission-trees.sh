#!/bin/sh
# 🌳️ Writes the release closure of every flow component root: audit-release-admission-trees.sh <output directory>
here=$(cd "$(dirname "$0")" && pwd); APP=${APP:-/private/tmp/claude-501/flowapp}; out=$1; mkdir -p "$out"
tree() { sh "$here/copy-run.sh" cargo --store=shared --configuration=release --offload=never --language=en -- tree --offline --manifest-path "$1" -p "$2" -e normal,build --target wasm32-wasip2 --prefix none -f '{p}|{f}' > "$out/$2.tree" 2> "$out/$2.err"; echo "$2 $?"; }
tree "$APP/🌎️hub/Cargo.toml" semio-hub-flow-component
for manifest in "$APP"/✏️s/🔌️plugins/🌊️flow/🧩️extensions/*/Cargo.toml; do
  name=$(grep -ho 'semio-s-plugin-flow-[a-z0-9-]*-component' "$manifest" "$(dirname "$manifest")"/*/*/*/Cargo.toml "$(dirname "$manifest")"/*/*/*/*/Cargo.toml 2>/dev/null | head -1)
  [ -n "$name" ] || name="semio-s-plugin-flow-$(basename "$(dirname "$manifest")" | sed 's/^[^a-z0-9]*//')-component"
  tree "$manifest" "$name"
done
