#!/bin/sh
# Runs the tests of every package under the Layout plugin (the workspace also lists other plugins, which --workspace would build).
# First builds them all past errors, then runs every package that compiled and names the ones that did not.
# layout-full.sh [log-name]
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../../../../../.." && pwd)
NAME=${1:-full}
ALL=$(find "$ROOT/✏️s/🔌️plugins/📏️layout" -name Cargo.toml -not -path '*/node_modules/*' -exec grep -hm1 '^name' {} + | cut -d'"' -f2 | grep '^semio-s-artifact-layout-' | sort -u)
flags() { for p in $1; do printf ' -p %s' "$p"; done; }
"$HERE/layout-cargo.sh" "$NAME-build" build --tests --keep-going $(flags "$ALL") > /dev/null
BAD=$(grep -aoE 'could not compile `[^`]+`' "$HERE/🗑️generated/$NAME-build.log" | cut -d'`' -f2 | sort -u)
echo "not compiled: ${BAD:-none}"
GOOD=$(printf '%s\n' $ALL | grep -vxF "${BAD:-none}")
N=60 "$HERE/layout-cargo.sh" "$NAME" test --no-fail-fast $(flags "$GOOD")
