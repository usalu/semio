#!/bin/zsh
# H157: rebuild the proof overlay of all staged files (stage-1, stage-2, H147 stage-2 first) and print the proof tests.
cd /Users/ueli/Documents/semio || exit 1
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"; PL="$L/🧪️tests/🪜️port-layering"; R="🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/🎮️registry/🔣️.json"
P="$PWD/$T/🧰️scripts/H157/proof"; ROOTP="$PWD"
STAGES=("$SP/H147/stage-2" "$SP/H157/stage-1" "$SP/H157/stage-2")
[ -d "$P" ] || python3 "$T/🧰️scripts/H157/make-proof.py" "${STAGES[@]}" >/dev/null
SCR=$(ls $P/X*/📜️script.ts 2>/dev/null | head -1); AR="$P/AR"
SCH="$P/L/🧬️schema/🚚️readme-move-source-authority/🔣️.json"
PARSING="$P/L/🧹️normalization/🧾️plan-parsing/🟦️.ts"
READ="(p: string) => readFileSync(p.endsWith(\"/🧾️plan-parsing/🟦️.ts\") ? \"$PARSING\" : p)"
subst="resolve(repoRoot, fixture.command.path)"$'\t'"\"$SCR\""
subst+=$'\n'"const repoRoot = resolve(libraryRoot, \"../../../../..\");"$'\t'"const repoRoot = \"$AR\";"
subst+=$'\n'"normalizationSourceFiles(sourcePath)"$'\t'"normalizationSourceFiles(sourcePath, $READ)"
subst+=$'\n'"normalizationSourceDeclarations(sourcePath)"$'\t'"normalizationSourceDeclarations(sourcePath, $READ)"
subst+=$'\n'"join(\"$ROOTP/$L/🧪️tests/🚚️readme-move-source-authority\", \"../../🧬️schema/🚚️readme-move-source-authority/🔣️.json\")"$'\t'"\"$SCH\""
subst+=$'\n'"throw new AggregateError(failures,\"Actual first-party public receiving and named contracts failed\")"$'\t'"throw new Error(failures.map((e:any)=>String(e?.message??e)).join(\"\\n---\\n\"))"
OPEN="$P/L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"
extra="fileURLToPath(new URL(\"../../\",import.meta.url))"$'\t'"\"$ROOTP/$L/\""$'\n'"readFileSync(join(library,row.owner),\"utf8\")"$'\t'"readFileSync(row.id===\"partition-opening\"?\"$OPEN\":join(library,row.owner),\"utf8\")"
TT="$L/🧪️tests"
LIVE=(--live="$TT/🧱️cargo-transaction-command-source/🟦️.ts" --live="$TT/🧱️fixture-law-ownership/🟦️.ts" --live="$TT/🧱️root-surface-abstraction-law-source/🟦️.ts" --live="$TT/🪟️windows-command-paths/🟦️.ts" --live="$TT/🔬️workspace-contract/📖️taxonomy-loading/🟦️.ts")
EX=(--extra="$PL/🟦️.ts" --extra="$PL/📋️schema.json" --extra="$PL/🧫️cases.json")
PROOF_SUBST="$subst" PROOF_SUBST_EXTRA="$extra" python3 "$T/🧰️scripts/H157/make-proof.py" "${STAGES[@]}" "${EX[@]}" "${LIVE[@]}" > /tmp/h157-proof-list.txt
mkdir -p "$AR/.codex" "$AR/$(dirname "$R")"; cp "$SP/H157/stage-1/tree/📋️project.json" "$AR/"; cp .mcp.json "$AR/"; cp .codex/config.toml "$AR/.codex/"; cp "$SP/H157/stage-1/tree/$R" "$AR/$R"
