#!/bin/sh
here="$(cd "$(dirname "$0")" && pwd)"
ws="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d"
o="$here/🗑️generated/ws19"
sh "$here/ws19-run-3d.sh" "$ws" "$o/d-live.txt" test -p semio-s-artifact-fem-3d-editor --test editor_live_cleanup --no-fail-fast --message-format short
sh "$here/ws19-run-3d.sh" "$ws" "$o/d-model.txt" test -p semio-s-artifact-fem-3d-model --test original_fem_receiving --no-fail-fast --message-format short
sh "$here/ws19-run-3d.sh" "$ws" "$o/d-snap.txt" test -p semio-s-artifact-fem-3d-snapshot-tests --no-fail-fast --message-format short
echo done > "$o/d-done.txt"
