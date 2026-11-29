#!/bin/zsh
# usage (cwd = checkout): make-proof.sh : rebuilds the cumulative proof overlay of H191/stage-1 over live (+ stage-2 affected module separately) and the raw siblings the tests read as text; prints the proof test files
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file"
G="$T/wave-1127/🗑️generated/H191"; P="$T/🧰️scripts/H191/proof"
python3 "$T/🧰️scripts/H172/make-cum-proof.py" "$P" "$G/tests1.txt" "$SP/H191/stage-1" > "$G/proof1.files" || exit 1
cp "$SP/H191/stage-1/tree/$B/🔣️.json" "$P/🔣️.json"
for f in "🟦️.ts" "⌨️command/🟦️.ts" "🏃️run/🟦️.ts" "🧪️vitest/🟦️.ts" "🧭️runner/🟦️.ts"; do mkdir -p "$P/$(dirname "$f")"; if [ -f "$SP/H191/stage-1/tree/$B/$f" ]; then cp "$SP/H191/stage-1/tree/$B/$f" "$P/$f"; else cp "$B/$f" "$P/$f"; fi; done
cp "$SP/H191/stage-1/tree/$B/🔣️.json" "$T/🧰️scripts/H191/census/policy.json"
