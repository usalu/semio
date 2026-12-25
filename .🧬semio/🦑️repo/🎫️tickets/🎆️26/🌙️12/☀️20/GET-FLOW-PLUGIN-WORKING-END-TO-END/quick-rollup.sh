#!/bin/sh
# ⚡️ Lists every missing export and file of the Flow entry of the copy in seconds: quick-rollup.sh; the five wasm packages it cannot resolve are expected
here=$(cd "$(dirname "$0")" && pwd -P); APP=${APP:-/private/tmp/claude-501/flowapp}; cd "$APP" || exit 2
"$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)" "$here/quick-rollup.ts" "$APP" '✏️s/🧑‍💻dev/🎭️variants/🌊️flow/🚀️entry/🟦️.ts' 2>&1 | grep -v '^$' | cut -c1-330
