#!/bin/zsh
# usage (cwd = checkout): chain17.sh : re-runs of the main test and the door test on the cumulative stages (A = H205+H92+stage-2, B = H205+H92), file by file on the real layout; rows in G/q.tsv
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H212"; SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
q(){ id=$(print -rn -- "$1$2" | shasum | cut -c1-8); print -r -- "$2" > "$G/f-$id.txt"; zsh "$T/🧰️scripts/H212/fgate.sh" "$G/r-$id.json" "$SP/H212/$1" tests "$G/f-$id.txt"; printf '%s\t%s\t%s\t%s\n' "$id" "$1" "$(cat $G/r-$id.json.exit)" "$2" >> "$G/q.tsv"; }
q cum-B "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧪️tests/🟦️.ts"
q cum-A "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🟦️.ts"
q cum-B "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🟦️.ts"
echo done > "$G/chain17.status"
