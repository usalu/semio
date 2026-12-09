#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"
L="${ACTIVATE_LOG:-$T/🗑️generated/activate-cad-react.txt}"
for i in $(seq 1 12); do
 "$T/📜️activate-cad-react.sh"
 if ! grep -qE "Source binding required|not promoted|^EXIT=(75|137|3)$" "$L" || grep -q "^EXIT=0$" "$L"; then break; fi
 cp "$L" "$T/🗑️generated/activate-attempt-$i.txt"; sleep 120
done
echo RETRY-DONE >> "$L"
