#!/usr/bin/env bash
# 📮️ 3D green laws in their own lane, retried while peers break the shared tree.
for try in $(seq 1 12); do
  RH_LANE=rh3 "/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/fem2d-redo-host-jobs-run.sh" g-3d "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d" -p semio-s-artifact-fem-3d-editor --test editor_app_2 -- refused --nocapture --test-threads=1
  grep -q "^running [0-9]* test" "/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/🗑️generated/rh/run-g-3d.log" && break; sleep 300
done
echo finished > "/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/🗑️generated/rh/green3d.done"
