#!/bin/sh
# Refreshes the frozen clone from the live tree without its times, keeps the old sources beside it, and builds the full Layout editor through its tests.
# While <clone>.refresh exists the other build scripts wait. A failed build leaves it in place, so the sources can be fixed or rolled back first.
set -u
ROOT=$(cd "$(dirname "$0")/../../../../../../.." && pwd)
HERE=$(cd "$(dirname "$0")" && pwd)
FROZEN=${FROZEN:-/private/tmp/claude-501/s/133567992844/scratchpad/frozen}
PREV=$FROZEN-prev-$(date +%H%M%S)
cd "$ROOT" || exit 1
: > "$FROZEN.refresh"
for pid in $(pgrep -f 'LAYOUT-CARD-EXTENSIONS/(layout|stdio)-cargo\.sh'); do while kill -0 "$pid" 2>/dev/null; do sleep 5; done; done
echo "idle $(date +%T)"
mkdir "$PREV" && cp -cR "$FROZEN/🧰️framework" "$FROZEN/✏️s" "$FROZEN/.cargo" "$FROZEN/Cargo.toml" "$FROZEN/Cargo.lock" "$PREV/" || exit 2
sync_tree() { rsync -rlpgoD --checksum --delete --exclude=node_modules --exclude=.cache --exclude=target "$1/" "$FROZEN/$1/"; }
sync_tree 🧰️framework & A=$!
sync_tree ✏️s & B=$!
sync_tree .cargo & C=$!
wait $A && wait $B && wait $C || exit 3
rsync -lpgo --checksum Cargo.toml Cargo.lock rust-toolchain.toml rustfmt.toml 📋️build-owners.json 📋️project.json "$FROZEN/" || exit 4
find "$FROZEN/✏️s/🔌️plugins/📏️layout" -type f -exec touch {} +
echo "synced $(date +%T), old sources in $PREV"
OUT=$(REFRESH=1 "$HERE/layout-cargo.sh" refresh test -p semio-s-artifact-layout-layout-editor-tests --no-run)
echo "$OUT"
case "$OUT" in *"exit 0, free"*) rm "$FROZEN.refresh"; echo "released $(date +%T)";; *) echo "held: $FROZEN.refresh";; esac
