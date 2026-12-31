#!/bin/bash
# ⛓️ chain.sh <letters>:<check|no-check>:<asset> …: one proof after the other in one slot, each log in 🗑️generated/q1/<asset>.log; waits for an earlier chain of q1 to end first.
T="$(cd "$(dirname "$0")/../.." && pwd)"; lock="$T/🗑️generated/q1/chain.lock"
until mkdir "$lock" 2>/dev/null; do sleep 2; done; trap 'rmdir "$lock"' EXIT
for job in "$@"; do IFS=: read -r letters mode asset <<< "$job"; "$T/proof.sh" "$letters" "$mode" "$asset" > "$T/🗑️generated/q1/$asset.log" 2>&1; echo "$(date +%H:%M) $job $(grep -E '^(rule findings|detached|REFUSED)' "$T/🗑️generated/q1/$asset.log" | tr '\n' ' ' | cut -c1-200)" >> "$T/🗑️generated/q1/chain.txt"; done
