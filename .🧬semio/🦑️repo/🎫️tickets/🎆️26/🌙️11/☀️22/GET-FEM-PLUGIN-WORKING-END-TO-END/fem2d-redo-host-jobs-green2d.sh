#!/usr/bin/env bash
# 📮️ 2D and framework green laws, retried while peers break the shared tree.
run() { tag=$1; shift; for try in $(seq 1 12); do "/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/fem2d-redo-host-jobs-run.sh" "$tag" "$@"; grep -q "^running [0-9]* test" "/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/🗑️generated/rh/run-$tag.log" && return; sleep 300; done; }
run g-reg /c/semio -p semio-plugin-reactor-jobs --lib -- a_cancel_of_an_unknown
run g-2df "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d" -p semio-s-artifact-fem-2d-editor --test editor_app_2 -- refused --nocapture --test-threads=1
echo finished > "/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/🗑️generated/rh/green2d.done"
