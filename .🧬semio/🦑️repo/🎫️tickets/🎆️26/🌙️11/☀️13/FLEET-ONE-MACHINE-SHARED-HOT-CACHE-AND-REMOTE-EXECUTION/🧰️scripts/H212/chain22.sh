#!/bin/zsh
# usage (cwd = checkout): chain22.sh : regenerates the declaration rows of stage-1 and runs the runner law test of stage-1 on the real layout
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H212"
zsh "$T/🧰️scripts/H212/regen-rows.sh" > "$G/regen.out" 2>&1
rm -f "$G/sweep-R.tsv" "$G/sweep-R.status"
zsh "$T/🧰️scripts/H212/sweep.sh" stage-1 "$G/tests-1r.txt" R
