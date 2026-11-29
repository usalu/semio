#!/bin/zsh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H203"; S="$T/🧰️scripts/H203"
FILE_BUDGET_MS=900000 ATTEMPTS=8 zsh "$S/slot-run.sh" "$G/a.jsonl" 3000 "$G/runA.list"
FILE_BUDGET_MS=900000 ATTEMPTS=8 zsh "$S/slot-run.sh" "$G/b.jsonl" 3000 "$G/cum-h175.list"
echo finished > "$G/both.done"
