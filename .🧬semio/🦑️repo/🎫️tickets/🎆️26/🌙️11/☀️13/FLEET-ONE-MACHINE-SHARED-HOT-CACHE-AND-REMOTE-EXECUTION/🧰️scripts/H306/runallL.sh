#!/bin/zsh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; O="$T/wave-1127/🗑️generated/H306"
files=("${(@f)$(cat $O/proofL-files.txt)}")
SEMIO_LANGUAGE=en nice -n 10 repo test-file --json "${files[@]}" > $O/allL.json 2> $O/allL.err
echo done $? > $O/allL.done
