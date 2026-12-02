#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
if [ "${1:-}" != --granted ]; then
  exec sh "$here/admit.sh" 1024 1 sh "$here/import-publish-trace.sh" --granted
fi
cd "$here/../../../../../../.."/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust
export RUST_MIN_STACK=67108864 SEMIO_CAD_OPEN_TRACE=1
exec /Users/ueli/t/cad-test-b/debug/build/semio-s-artifact-cad-cad-editor/0a3780aead9f45a3/out/cad_editor_import_media-0a3780aead9f45a3 --exact geometry_media_and_owners::cad_owned_geometry_media_settles_renders_and_undo_redoes_atomically --nocapture
