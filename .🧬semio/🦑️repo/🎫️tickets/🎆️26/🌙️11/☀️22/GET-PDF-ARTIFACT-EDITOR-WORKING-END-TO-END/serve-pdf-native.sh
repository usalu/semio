#!/bin/sh
set -eu
ticket=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$ticket/../../../../../../.."
if command -v bun >/dev/null 2>&1; then exec bun "$ticket/serve-pdf-native.ts"; fi
for runtime in .cache/b/t/m/bun/*/bun .cache/b/t/m/bun/*/bun.exe; do
    if [ -x "$runtime" ]; then exec "$runtime" "$ticket/serve-pdf-native.ts"; fi
done
exec repo tools exec --light bun -- "$ticket/serve-pdf-native.ts"
