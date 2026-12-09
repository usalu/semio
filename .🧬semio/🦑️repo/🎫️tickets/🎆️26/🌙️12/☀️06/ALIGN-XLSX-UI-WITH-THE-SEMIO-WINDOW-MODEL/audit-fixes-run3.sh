#!/bin/zsh
# 🧪️ Re-runs the editing crate, then the XLSX laws of the audit fixes.
T="$(cd "$(dirname "$0")" && pwd)"; L="$T/🗑️generated/fixes"
export MIN_DISK_GIB=12
"$T/contract-cargo.sh" test -p semio-s-artifact-stdio-contract-editing > "$L/editing2.log" 2>&1; echo "editing2 exit $?" >> "$L/summary2.log"
"$T/audit-fixes-run2.sh"
