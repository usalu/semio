#!/usr/bin/env bash
# 📮️ Retries the green law runs until the shared tree compiles (peers edit the framework live). Usage: fem2d-redo-host-jobs-green.sh
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; R="$T/fem2d-redo-host-jobs-run.sh"; A="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
ran() { grep -q "^running [0-9]* tests\|^running [0-9]* test$" "$T/🗑️generated/rh/run-$1.log"; }
for try in $(seq 1 24); do
  "$R" g-2dn "$A/◻️2d" -p semio-s-artifact-fem-2d-editor --test editor_app_2 -- refused --nocapture --test-threads=1
  ran g-2dn && break; sleep 300
done
for try in $(seq 1 24); do
  RH_LANE=rh3 "$R" g-3d "$A/🧊️3d" -p semio-s-artifact-fem-3d-editor-results-window --lib -- refused --nocapture --test-threads=1
  ran g-3d && break; sleep 300
done
echo finished > "$T/🗑️generated/rh/green.done"
