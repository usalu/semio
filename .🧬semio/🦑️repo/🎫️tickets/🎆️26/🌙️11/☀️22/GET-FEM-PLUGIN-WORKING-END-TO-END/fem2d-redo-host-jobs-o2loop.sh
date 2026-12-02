#!/usr/bin/env bash
# 🔁️ Retries the O2 law run until the shared tree compiles. Usage: fem2d-redo-host-jobs-o2loop.sh <tag> <filter>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; A="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
for n in 1 2 3 4 5 6 7 8; do
  RH_LANE=redo-o2 "$T/fem2d-redo-host-jobs-run.sh" "$1$n" "$A/◻️2d" --config 'profile.dev.package."*".opt-level=2' --config 'profile.test.package."*".opt-level=2' -p semio-s-artifact-fem-2d-editor --test editor_app_2 -- "$2" --nocapture --test-threads=1
  grep -q "^running [0-9]* test" "$T/🗑️generated/rh/run-$1$n.log" && break
  sleep 300
done
echo "$n" > "$T/🗑️generated/rh/$1.done"
