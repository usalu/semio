#!/bin/zsh
# usage (cwd = checkout): restage-writers.sh   recopies the run door from LIVE, reapplies the edit, rewrites the manifest and builds the proof overlay
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; S="$T/🧰️scripts/H278"; G="$T/wave-1127/🗑️generated/H278"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad; ST=$SP/H278/stage-writers/tree
F="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🏃️run/🟦️.ts"; mkdir -p "$G" "$(dirname "$ST/$F")"
cp "$F" "$ST/$F" && python3 "$S/edit-run.py" "$ST/$F" || exit 1
python3 "$S/mk-stage.py" "$SP/H278/stage-writers" h278-writers "Driver writers: every repo command that writes registers its process as a live writer of the tickets it works in, so the ownership guard sees it" '["stage-ownership"]' || exit 1
python3 "$S/make-proof.py" "$S/proof-w" "$S/spec-writers.json" "$SP/H273/stage-ownership" "$SP/H278/stage-writers" > "$G/files-writers.txt"
