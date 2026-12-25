#!/bin/sh
# ⚡️ Links the Forms browser entry of the copy with Bun in seconds and prints every missing export and file at once: quick-bundle.sh
here=$(cd "$(dirname "$0")" && pwd -P); APP=${APP:-/private/tmp/claude-501/formsapp}; out="$here/🗑️generated/quick-bundle"; mkdir -p "$out"; cd "$APP" || exit 2
"$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)" build '✏️s/🧑‍💻dev/🎭️variants/📋️forms/🚀️entry/🟦️.ts' --target bun --outdir "$out/js" --metafile="$out/meta.json" --external 'node:url' --external '*.wasm' --external 'virtual:*' --external '/🖼️assets/*' --external '@semio-tech/flow-core*' --external '@semio-tech/framework-editor-rs' --external '@semio-tech/framework-surface-rs' --external '@semio-tech/framework-os-node-graph-rs*' --external '*?raw' --external '*?url' --external '*&url' --external '*?worker' --external '*stdio-format-claims.json' > "$out/log.txt" 2>&1
grep -E -A2 '^error' "$out/log.txt" | grep -v '^--' | sed 's|/private/tmp/claude-501/formsapp/||' | cut -c1-330 | head -80; grep -c '^error' "$out/log.txt"
rm -rf "$out/js"
