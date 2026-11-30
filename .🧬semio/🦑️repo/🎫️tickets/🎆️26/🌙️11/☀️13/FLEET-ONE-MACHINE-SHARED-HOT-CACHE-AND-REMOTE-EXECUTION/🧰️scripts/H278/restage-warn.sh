#!/bin/zsh
# usage (cwd = checkout): restage-warn.sh   recopies the land flow, the replica and its schema from LIVE, reapplies the edits, rewrites the manifest and builds the proof overlay
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; S="$T/🧰️scripts/H278"; G="$T/wave-1127/🗑️generated/H278"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad; ST=$SP/H278/stage-warn/tree
R="🧰️framework/🛍️products/🦑️repo/🔨️modules"; FLOW="$R/📚️library/🏗️build/🚉️land/🧭️flow/🟦️.ts"; REP="$R/🤝️shared-worktree/🔁️replica/🟦️.ts"; SCH="$R/🤝️shared-worktree/🔁️replica/🧬️schema/🔣️.json"; mkdir -p "$G"
for f in "$FLOW" "$REP" "$SCH"; do mkdir -p "$(dirname "$ST/$f")"; cp "$f" "$ST/$f"; done
python3 "$S/edit-flow.py" "$ST/$FLOW" || exit 1
python3 "$S/edit-replica.py" "$ST/$REP" "$ST/$SCH" || exit 1
python3 "$S/mk-stage.py" "$SP/H278/stage-warn" h278-warn "Claim warnings: repo land names every changeset path another live agent claimed, the replica says a claimed event for published and applied paths of foreign claims" '["h278-verb"]' || exit 1
python3 "$S/make-proof.py" "$S/proof-x" "$S/spec-warn.json" "$SP/H273/stage-claims" "$SP/H278/stage-verb" "$SP/H278/stage-warn" > "$G/files-warn.txt"
