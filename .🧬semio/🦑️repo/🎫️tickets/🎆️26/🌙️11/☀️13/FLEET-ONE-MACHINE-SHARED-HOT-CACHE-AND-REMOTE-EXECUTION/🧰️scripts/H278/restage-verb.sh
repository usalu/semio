#!/bin/zsh
# usage (cwd = checkout): restage-verb.sh   recopies every shared file of the claim-verb stage from LIVE, reapplies the edits, regenerates the help fixture from a proof overlay and rewrites the stage manifest
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; S="$T/🧰️scripts/H278"; G="$T/wave-1127/🗑️generated/H278"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad; ST=$SP/H278/stage-verb/tree
R="🧰️framework/🛍️products/🦑️repo/🔨️modules"; B="$R/📚️library/🏗️build"; mkdir -p "$G"
for f in "$B/⚙️operations/🔣️catalog.json" "$B/⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json" "$R/🔌️mcp/🖼️assets/🏗️build-surface.json" "$R/🔌️mcp/🧪️tests/🧫️fixtures/🏗️build-surface.json" "$B/📜️script.ts" "$B/⚙️operations/🧪️tests/🛗️requires/🔣️.json" "$B/⚙️operations/🧬️schema/🔣️.json" "$B/⚙️operations/🧪️tests/🧫️fixtures/🧭️scoping/🔣️.json"; do mkdir -p "$ST/$(dirname "$f")"; cp "$f" "$ST/$f"; done
python3 "$S/edit-catalog.py" "$ST/$B/⚙️operations/🔣️catalog.json" || exit 1
python3 "$S/edit-surface.py" "$ST/$R/🔌️mcp" || exit 1
python3 "$S/edit-misc.py" "$ST/$B/⚙️operations/🔣️catalog.json" "$ST/$B/⚙️operations/🧬️schema/🔣️.json" "$ST/$B/⚙️operations/🧪️tests/🧫️fixtures/🧭️scoping/🔣️.json" "$ST/$B/⚙️operations/🧪️tests/🛗️requires/🔣️.json" || exit 1
python3 "$S/edit-script.py" "$ST/$B/📜️script.ts" || exit 1
python3 "$S/make-proof.py" "$S/proof" "$S/spec-verb.json" "$SP/H273/stage-claims" "$SP/H278/stage-verb" > "$G/files-verb.txt" || exit 1
O="$S/proof/m/📚️library/🏗️build/⚙️operations"; cp "$S/gen-help.ts" "$O/gen-help.ts"
( cd "$O" && BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun gen-help.ts "$PWD/gen-help.out.json" ) || exit 1
cp "$O/gen-help.out.json" "$ST/$B/⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json"
python3 "$S/make-proof.py" "$S/proof" "$S/spec-verb.json" "$SP/H273/stage-claims" "$SP/H278/stage-verb" > "$G/files-verb.txt" || exit 1
python3 "$S/mk-stage.py" "$SP/H278/stage-verb" h278-verb "Claim command: repo claim add/release/list/who with its catalogue entry, four MCP tools and help snapshots" '["stage-claims"]'
