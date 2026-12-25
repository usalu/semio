#!/bin/sh
# 🧪️ Inside a held build turn: lib tests of the remodel crates, the editor integration test and the two framework laws of track tools. Stages in 🗑️generated/tools-stage*. Usage (repo root): sh <this file>
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
g="$ticket/🗑️generated"
p=semio-s-artifact-remodel-remodeling
sh "$ticket/🐍️tools-turn-build.sh" "$p-editor-kit $p-modes $p-io $p-cmd-workflow $p-viewer $p-panels $p-editor" || { grep -E -A14 '^error' "$g/tools-build.log" | head -80; exit 1; }
e=$(mktemp -d "$PWD/$g/run.XXXXXX"); echo "$e" > "$g/tools-stage-editor"
SEMIO_TICKET_BUILD_LOCKED=1 SEMIO_TICKET_RUN_STAGE=$e SEMIO_TRACK=tools sh "$ticket/🐍️cargo-editor-test.sh" > "$g/tools-build-editor.log" 2>&1 || { grep -E -A14 '^error' "$g/tools-build-editor.log" | head -80; exit 1; }
f=$(mktemp -d "$PWD/$g/run.XXXXXX"); echo "$f" > "$g/tools-stage-framework"
CARGO_BUILD_JOBS=4 sh "$ticket/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$g/b\"" --config "build.build-dir=\"$g/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$HOME/.rb/rm/Cargo.toml" -p semio-os-infinite-world-cursors -p semio-plugin-reactor-app --features semio-os-infinite-world-cursors/testkit --lib --test world_cursors_unit --no-run --message-format=json-render-diagnostics > "$f/build.json" 2> "$g/tools-build-framework.log" || { grep -E -A14 '^error' "$g/tools-build-framework.log" | head -60; exit 1; }
python3 -I "$ticket/🐍️run-test-binaries.py" collect "$f"
echo "all built $(date +%T)"
