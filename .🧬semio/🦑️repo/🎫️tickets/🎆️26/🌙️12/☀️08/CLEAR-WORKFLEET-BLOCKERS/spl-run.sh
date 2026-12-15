#!/bin/sh
# SPL part B: one cargo at a time, logs under 🗑️generated/spl
cd /Users/ueli/Documents/semio || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/spl"
run() { name=$1; shift; SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- "$@" > "$G/$name.log" 2>&1; echo "$name rc=$? $(/usr/bin/grep -h '^test result' "$G/$name.log" | tr '\n' ' ')" >> "$G/summary.txt"; }
run seed test -p semio-framework-replica-manifest-proof --test seed
run attest test -p semio-framework-attest
for i in 1 2 3; do
  run tiers$i test -p semio-framework-replica-tiers
  run apply$i test -p semio-framework-replica-apply
  run engine$i test -p semio-framework-replica-engine --test scenarios
  run daemon$i test -p semio-framework-replica-daemon --lib
done
echo done >> "$G/summary.txt"
