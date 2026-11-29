#!/usr/bin/env bash
# Usage: prove.sh  three consecutive full presentation suite runs (each retried only on the foreign "sources changed" error).
T="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
for n in ${RUNS:-1 2 3}; do RUN_NAME=p$n TAIL=30 timeout 9000 "$T/retry-run.sh" $(tr '\n' ' ' < "$T/🗑️generated/mods.txt") > "$T/🗑️generated/proof-$n.txt" 2>&1; echo "run $n rc=$?" >> "$T/🗑️generated/proof-summary.txt"; done
