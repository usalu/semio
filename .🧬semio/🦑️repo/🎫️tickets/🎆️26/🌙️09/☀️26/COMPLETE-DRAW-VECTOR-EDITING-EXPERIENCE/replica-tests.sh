#!/bin/sh
# 🛰️ Runs the replica crate tests with one job; run only while no other build of ours runs.
cd /Users/ueli/Documents/semio || exit 1
log=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🗑️generated/${1:-replica-tests-1.log}"
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --no-fail-fast -p semio-framework-replica-engine -p semio-framework-replica-engine-refresh -p semio-framework-replica-engine-history -p semio-framework-replica-daemon -p semio-framework-replica-git -p semio-framework-replica-tiers -p semio-framework-replica-journal --lib --test scenarios >"$log" 2>&1
status=$?
echo "EXIT=$status" >>"$log"
exit $status
