#!/bin/sh
# 🔏️ site-hashes.sh [site folder]: the SHA-256 of the files a round's result belongs to: index.html, the app bundle and the core modules as served.
cd "${1:-$HOME/norms-web/.out/norms/site-final-5}" || exit 2
find index.html assets/*app-*.js 🔌️plugin-modules -type f \( -name index.html -o -name '*app-*.js' -o -name '*.wasm*' \) | LC_ALL=C sort | while IFS= read -r file; do printf '%s  %s\n' "$(shasum -a 256 "$file" | cut -c1-64)" "$file"; done
