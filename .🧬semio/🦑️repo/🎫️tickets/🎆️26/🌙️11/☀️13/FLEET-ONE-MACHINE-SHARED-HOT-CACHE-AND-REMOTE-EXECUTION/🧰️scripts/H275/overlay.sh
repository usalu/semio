#!/bin/zsh
# usage: overlay.sh <run>: builds the proof overlay <run> from the cumulative merged tree plus the sibling live files, writes G/<run>.{all,map,full,syn}
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; S="$T/🧰️scripts/H275"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
G="$T/wave-1127/🗑️generated/H275"; run=$1; ex=()
for e in $(cat "$S/also.txt"); do ex+=(--also "$e"); done
python3 "$S/make-proof.py" $run $SP/H275/merged "${ex[@]}" > "$G/$run.all" 2> "$G/$run.map" || exit 1
python3 "$S/filter.py" "$G/$run.all" "$G/$run.map" "$S/exclude.txt" > "$G/$run.full"; grep "/syn/" "$G/$run.all" > "$G/$run.syn"; grep "/hdiutil/" "$G/$run.all" > "$G/$run.hdiutil"; grep "/go/t/" "$G/$run.all" > "$G/$run.go"
python3 -I "$S/fixroot.py" "$S/proof/$run"
wc -l < "$G/$run.full"
