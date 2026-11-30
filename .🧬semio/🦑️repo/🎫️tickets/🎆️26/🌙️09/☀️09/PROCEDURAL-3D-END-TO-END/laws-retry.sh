#!/bin/sh
# 🧪️ Reruns the generation3d editor-unit laws while a concurrent edit breaks an unrelated dependency; usage: laws-retry.sh LOGNAME
cd "$(dirname "$0")/../../../../../../.." || exit 1
T="$(pwd)/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END"
n=0
while [ $n -lt 12 ]; do
  n=$((n+1))
  repo cargo --store=shared --configuration=prototype -- test --offline --locked -j1 --manifest-path "✏️s/🧑‍💻dev/🧩️composition/📦️packages/🦀️rust/Cargo.toml" -p semio-s-composition-laws --test generation3d-app-laws-editor-unit -- a_resumable_phase_answer a_poll_that_changed_nothing --nocapture --test-threads=1 > "$T/🗑️generated/$1.log" 2>&1
  grep -qE "^error(\[E[0-9]+\])?: " "$T/🗑️generated/$1.log" && ! grep -q "semio-s-composition-laws" "$T/🗑️generated/$1.log" || break
  sleep 180
done
echo "exit attempts $n" >> "$T/🗑️generated/$1.log"
