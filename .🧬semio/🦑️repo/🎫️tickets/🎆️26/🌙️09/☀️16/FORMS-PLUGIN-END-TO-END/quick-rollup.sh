#!/bin/sh
# ⚡️ Runs quick-rollup.ts on the Forms entry of the copy: quick-rollup.sh
here=$(cd "$(dirname "$0")" && pwd -P); APP=${APP:-/private/tmp/claude-501/formsapp}; cd "$APP" || exit 2
"$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)" "$here/quick-rollup.ts" "$APP" '✏️s/🧑‍💻dev/🎭️variants/📋️forms/🚀️entry/🟦️.ts' > "$here/🗑️generated/quick-rollup.txt" 2> "$here/🗑️generated/quick-rollup.err"; echo "exit $?"
grep -v '^$' "$here/🗑️generated/quick-rollup.txt" | cut -c1-330 | tail -50; tail -5 "$here/🗑️generated/quick-rollup.err" | cut -c1-300
