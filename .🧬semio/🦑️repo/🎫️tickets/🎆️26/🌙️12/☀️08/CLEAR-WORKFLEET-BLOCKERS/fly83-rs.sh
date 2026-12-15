#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 2
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly83"
export SEMIO_LANGUAGE=en
for run in 1 2; do
 for c in semio-framework-replica-engine semio-framework-replica-daemon semio-framework-replica-tiers semio-framework-attest; do
  repo cargo --store=shared --configuration=prototype -- test -p $c > "$G/rs-$c-$run.txt" 2>&1; rc=$?
  echo "run$run $c rc=$rc $(/usr/bin/grep -E '^test result' "$G/rs-$c-$run.txt" | /usr/bin/grep -v ' 0 passed; 0 failed' | tr '\n' ' ' | cut -c1-200)" >> "$G/rs.status"
 done
done
echo DONE >> "$G/rs.status"
