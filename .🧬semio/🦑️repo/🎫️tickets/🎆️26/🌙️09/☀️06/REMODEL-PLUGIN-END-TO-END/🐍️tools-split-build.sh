#!/bin/sh
# 🧪️ Inside a held build turn: lib tests and the editor integration test of track toolss (display change and crate split). Usage (repo root): sh <this file>
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
g="$ticket/🗑️generated"
p=semio-s-artifact-remodel-remodeling
s=$(mktemp -d "$PWD/$g/run.XXXXXX"); echo "$s" > "$g/tools-stage-split"
SEMIO_TICKET_BUILD_LOCKED=1 SEMIO_TICKET_RUN_STAGE=$s SEMIO_TRACK=toolss sh "$ticket/🐍️cargo-multi-test.sh" "$p-editor-kit $p-mesh-export $p-mesh-edit $p-cmd-view $p-cmd-workflow $p-io $p-modes $p-viewer $p-panels $p-editor" > "$g/tools-build-split.log" 2>&1
a=$?; echo "libs $a"; grep -E -A14 '^error' "$g/tools-build-split.log" | awk '/repeating once/{exit}1' | head -120
e=$(mktemp -d "$PWD/$g/run.XXXXXX"); echo "$e" > "$g/tools-stage-split-editor"
[ $a = 0 ] && { SEMIO_TICKET_BUILD_LOCKED=1 SEMIO_TICKET_RUN_STAGE=$e SEMIO_TRACK=toolss sh "$ticket/🐍️cargo-editor-test.sh" > "$g/tools-build-split-editor.log" 2>&1; echo "editor $?"; grep -E -A14 '^error' "$g/tools-build-split-editor.log" | awk '/repeating once/{exit}1' | head -80; }
date +%T
