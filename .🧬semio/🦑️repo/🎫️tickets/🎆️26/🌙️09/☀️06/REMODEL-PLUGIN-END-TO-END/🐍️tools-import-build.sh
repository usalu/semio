#!/bin/sh
# 🧪️ Inside a held build turn: the glTF node transforms (~/.rb/work/tools-gltf/rm) and the model import (track tools5). Usage (repo root): sh <this file> remodel|gltf
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
g="$ticket/🗑️generated"
p=semio-s-artifact-remodel-remodeling
show() { grep -E -A14 '^error' "$1" | awk '/repeating once/{exit}1' | head -90; }
if [ "$1" = remodel ]; then
  s=$(mktemp -d "$PWD/$g/run.XXXXXX"); echo "$s" > "$g/tools-stage-import"
  SEMIO_TICKET_BUILD_LOCKED=1 SEMIO_TICKET_RUN_STAGE=$s SEMIO_TRACK=tools5 sh "$ticket/🐍️cargo-multi-test.sh" "$p-io $p-cmd-ingest $p-modes $p-panels $p-editor" > "$g/tools-build-import.log" 2>&1; a=$?; echo "libs $a"; show "$g/tools-build-import.log"
  [ $a = 0 ] || exit 1
  e=$(mktemp -d "$PWD/$g/run.XXXXXX"); echo "$e" > "$g/tools-stage-import-editor"
  SEMIO_TICKET_BUILD_LOCKED=1 SEMIO_TICKET_RUN_STAGE=$e SEMIO_TRACK=tools5 sh "$ticket/🐍️cargo-editor-test.sh" > "$g/tools-build-import-editor.log" 2>&1; a=$?; echo "editor $a"; show "$g/tools-build-import-editor.log"
else
  for row in "mesh:🗄️stdio/🗿️artifacts/🧿️semio:semio-s-artifact-stdio-semio-mesh-import" "gen3d:🌀️procedural/🗿️artifacts/🧊️generation3d:semio-s-artifact-procedural-3d-io"; do
    name=${row%%:*}; rest=${row#*:}; manifest="$HOME/.rb/rm/✏️s/🔌️plugins/${rest%:*}/Cargo.toml"; package=${rest##*:}
    s=$(mktemp -d "$PWD/$g/run.XXXXXX"); echo "$s" > "$g/tools-stage-$name"
    CARGO_BUILD_JOBS=4 sh "$ticket/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$manifest" -p "$package" --lib --no-run --message-format=json-render-diagnostics > "$s/build.json" 2> "$g/tools-build-$name.log"; a=$?; echo "$name $a"; show "$g/tools-build-$name.log"
    [ $a = 0 ] && python3 -I "$ticket/🐍️run-test-binaries.py" collect "$s"
  done
fi
date +%T
