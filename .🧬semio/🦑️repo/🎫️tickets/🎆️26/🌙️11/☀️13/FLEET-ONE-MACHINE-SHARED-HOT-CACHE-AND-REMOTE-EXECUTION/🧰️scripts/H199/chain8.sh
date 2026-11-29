#!/bin/zsh
# usage (cwd = checkout): chain8.sh : the worker-only gates of H199 through the fleet gate port with the staged files at their real paths: type check and tests of the re-staged H92, of H92 + stage-2 and of stage-1, with the live baseline of every test file
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H199"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
F="$T/🧰️scripts/H199/fgate.sh"
zsh $F "$G/g-tc-s1.json" "$SP/H191/stage-1" typecheck -
zsh $F "$G/g-tc-92.json" "$SP/H199/stage-H92" typecheck -
zsh $F "$G/g-tc-92-2.json" "$SP/H199/stage-H92-2" typecheck -
zsh $F "$G/g-t-base.json" none tests "$G/list-base.txt"
zsh $F "$G/g-t-s1.json" "$SP/H191/stage-1" tests "$G/list-s1.txt"
zsh $F "$G/g-t-92.json" "$SP/H199/stage-H92" tests "$G/list-92.txt"
zsh $F "$G/g-t-92-2.json" "$SP/H199/stage-H92-2" tests "$G/list-92.txt"
echo done > "$G/chain8.status"
