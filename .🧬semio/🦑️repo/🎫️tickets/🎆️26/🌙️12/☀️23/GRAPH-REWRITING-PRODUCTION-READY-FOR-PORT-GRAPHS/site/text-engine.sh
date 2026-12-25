#!/bin/sh
# ✍️ Links the text editor engine in the frozen copy and publishes it into this site's state. Usage: text-engine.sh
T="$(cd "$(dirname "$0")" && pwd)"; G="$(cd "$T/../../GIS-PLUGIN-PRODUCTION-READY/site" && pwd)"
live="${T%%/.🧬semio/*}"; editor=🧰️framework/🔨️modules/✍️editor
cd "$live" && python3 -I "$G/clone.py" ~/.g/gis "$editor" || exit 1
cd "$G" || exit 1
GIS_TARGET="$HOME/.g/target" sh plain-cargo.sh build --release --keep-going --config "$HOME/.g/engine.toml" -p semio-framework-editor-component --target wasm32-unknown-unknown --manifest-path 🧰️framework/Cargo.toml > "$T/../🗑️generated/site/build-text-engine.log" 2>&1 || { grep -aE -A8 '^error' "$T/../🗑️generated/site/build-text-engine.log" | head -60; exit 1; }
sh "$T/run.sh" bun "$T/engine.ts" "$HOME/.g/target/wasm32-unknown-unknown/release" "$HOME/.g/tools/bin/wasm-bindgen" editor
