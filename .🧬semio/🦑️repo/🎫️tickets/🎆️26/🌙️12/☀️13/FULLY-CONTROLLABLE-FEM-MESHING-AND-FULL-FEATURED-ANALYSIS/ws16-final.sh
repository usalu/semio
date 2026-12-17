#!/bin/sh
G="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS/🗑️generated/ws16"
P=semio-s-artifact-fem-3d
run() { name="$1"; shift; "$G/ctr.sh" "final-$name" --no-fail-fast "$@"; }
run mutations -p $P-mutations
run model -p $P-model
run root -p $P
run scene -p $P-scene
run engine -p $P-engine
run snapshot-tests -p $P-snapshot-tests
run editor-lib -p $P-editor --lib
run editor-live -p $P-editor --test editor_live_cleanup
run editor-app -p $P-editor --test editor_app
run editor-app-2 -p $P-editor --test editor_app_2
run io -p $P-io
run session -p $P-editor-session
run visual-job -p $P-editor-visual-job --lib -- --test-threads 3
run visual-doc -p $P-editor-visual-job --doc
echo finished > "$G/final-done.txt"
