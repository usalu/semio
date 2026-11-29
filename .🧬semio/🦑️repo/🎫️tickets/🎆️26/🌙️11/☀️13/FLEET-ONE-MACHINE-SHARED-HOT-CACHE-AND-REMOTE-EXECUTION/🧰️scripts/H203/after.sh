#!/bin/zsh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H203"; S="$T/🧰️scripts/H203"
until [ -f "$G/both.done" ]; do sleep 10; done
FILE_BUDGET_MS=900000 ATTEMPTS=8 zsh "$S/slot-run.sh" "$G/c.jsonl" 3000 "$G/probe.list"
echo finished > "$G/after.done"
