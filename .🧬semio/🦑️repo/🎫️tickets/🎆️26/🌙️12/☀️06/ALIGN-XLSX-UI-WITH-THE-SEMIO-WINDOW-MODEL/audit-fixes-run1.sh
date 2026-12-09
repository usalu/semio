#!/bin/zsh
# 🧪️ Runs the contract-side tests for the audit fixes one after another.
T="$(cd "$(dirname "$0")" && pwd)"; L="$T/🗑️generated/fixes"
export MIN_DISK_GIB=12
for spec in "editing:semio-s-artifact-stdio-contract-editing" "details:semio-s-artifact-stdio-contract-editing-details" "contract:semio-s-artifact-stdio-contract"; do
  n=${spec%%:*}; p=${spec#*:}
  "$T/contract-cargo.sh" test -p $p > "$L/$n.log" 2>&1; echo "$n exit $?" >> "$L/summary.log"
done
