#!/bin/zsh
# usage (cwd = checkout): chain.sh : the fleet gate checks of H199 one after the other (stage-1, then H92+stage-2 cumulative), each in its own proof slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H199"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
zsh "$T/🧰️scripts/H199/gate.sh" "$G/check-stage1.txt" "$SP/H191/stage-1" "$SP/H191/stage-1"
zsh "$T/🧰️scripts/H199/gate.sh" "$G/check-h92-2.txt" "$SP/H199/stage-H92-2" "$SP/H199/stage-H92-2"
