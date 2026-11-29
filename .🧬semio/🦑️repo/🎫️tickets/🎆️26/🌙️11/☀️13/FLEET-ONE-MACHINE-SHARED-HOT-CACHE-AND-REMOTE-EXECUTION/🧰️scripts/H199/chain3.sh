#!/bin/zsh
# usage (cwd = checkout): chain3.sh <pid-to-wait-for> : after that process ends, the fleet gate check of the cumulative H92 + stage-2 stage
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H199"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
while kill -0 "$1" 2>/dev/null; do sleep 20; done
zsh "$T/🧰️scripts/H199/gate.sh" "$G/check-h92-2.txt" "$SP/H199/stage-H92-2" "$SP/H199/stage-H92-2"
