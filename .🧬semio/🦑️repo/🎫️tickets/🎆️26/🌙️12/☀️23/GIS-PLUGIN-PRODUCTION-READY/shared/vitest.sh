#!/bin/sh
# 🏎️ Usage: vitest.sh <test file>... (paths relative to the repository root)
[ $# -gt 0 ] || { echo "usage: vitest.sh <test file>..." >&2; exit 2; }
cd "$(dirname "$0")/../../../../../../../.." || exit 1
exec repo capacity run --memory=700 --language=en -- "$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)" node_modules/vitest/vitest.mjs run --root "$PWD" --maxWorkers=2 --config "$(dirname "$0" | sed "s#^[^/]#$PWD/&#")/vitest.config.mjs" "$@"
