#!/usr/bin/env bash
# 📮️ Usage: fem2d-redo-host-jobs-retry.sh <tag> <cwd> <cargo test args...>: reruns one law group until the shared tree compiles (peers edit it live), then writes <tag>.done.
tag=$1
for try in $(seq 1 16); do "/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/fem2d-redo-host-jobs-run.sh" "$@"; grep -q "^running [0-9]* test" "/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/🗑️generated/rh/run-$tag.log" && break; sleep 240; done
echo finished > "/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/🗑️generated/rh/$tag.done"
