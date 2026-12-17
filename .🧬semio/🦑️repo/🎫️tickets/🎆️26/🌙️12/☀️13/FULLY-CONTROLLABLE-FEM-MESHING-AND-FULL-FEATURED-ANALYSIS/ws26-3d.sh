#!/bin/sh
here="$(cd "$(dirname "$0")" && pwd)"
ws="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d"
o="$here/🗑️generated/ws26"
sh "$here/ws19-run-3d.sh" "$ws" "$o/u-model.txt" test -p semio-s-artifact-fem-3d-model --no-fail-fast --message-format short
sh "$here/ws19-run-3d.sh" "$ws" "$o/u-editor.txt" test -p semio-s-artifact-fem-3d-editor --no-fail-fast --message-format short
sh "$here/ws19-run-3d.sh" "$ws" "$o/u-snap.txt" test -p semio-s-artifact-fem-3d-snapshot-tests --no-fail-fast --message-format short
echo done > "$o/u-done.txt"
