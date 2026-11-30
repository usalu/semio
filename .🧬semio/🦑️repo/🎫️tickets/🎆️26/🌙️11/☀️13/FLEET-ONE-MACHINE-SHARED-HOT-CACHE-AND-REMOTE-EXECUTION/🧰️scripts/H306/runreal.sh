#!/bin/zsh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; O="$T/wave-1127/🗑️generated/H306"
files=("${(@f)$(cat $T/🧰️scripts/H306/realreds.txt)}")
SEMIO_LANGUAGE=en nice -n 10 repo test-file --json "${files[@]}" > $O/real.json 2> $O/real.err
echo done $? > $O/real.done
