#!/bin/zsh
# H166: rebuild the proof overlay (H147 stage-2, H157 stage-1..2, H166 stage-1..2) and list the proof tests.
cd /Users/ueli/Documents/semio || exit 1; setopt nonomatch
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"; TT="$L/🧪️tests"; R="🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/🎮️registry/🔣️.json"
P="$PWD/$T/🧰️scripts/H166/proof"; ROOTP="$PWD"; AR="$P/AR"
STAGES=("$SP/H147/stage-2" "$SP/H157/stage-1" "$SP/H157/stage-2" "$SP/H166/stage-1" "$SP/H166/stage-2")
SCR=$(ls $P/X*/📜️script.ts 2>/dev/null | head -1)
[ -d "$P" ] || python3 "$T/🧰️scripts/H166/make-proof.py" "${STAGES[@]}" >/dev/null
SCR=$(ls $P/X*/📜️script.ts 2>/dev/null | head -1)
SCH="$P/L/🧬️schema/🚚️readme-move-source-authority/🔣️.json"; PARSING="$P/L/🧹️normalization/🧾️plan-parsing/🟦️.ts"
READ="(p: string) => readFileSync(p.endsWith(\"/🧾️plan-parsing/🟦️.ts\") ? \"$PARSING\" : p)"
TAB=$'\t'; NL=$'\n'
subst="resolve(repoRoot, fixture.command.path)${TAB}\"$SCR\"${TAB}manifestless"
subst+="${NL}const repoRoot = resolve(libraryRoot, \"../../../../..\");${TAB}const repoRoot = \"$AR\";${TAB}agent-client-configuration"
subst+="${NL}normalizationSourceFiles(sourcePath)${TAB}normalizationSourceFiles(sourcePath, $READ)${TAB}readme-move"
subst+="${NL}normalizationSourceDeclarations(sourcePath)${TAB}normalizationSourceDeclarations(sourcePath, $READ)${TAB}readme-move"
subst+="${NL}join(\"$ROOTP/$L/🧪️tests/🚚️readme-move-source-authority\", \"../../🧬️schema/🚚️readme-move-source-authority/🔣️.json\")${TAB}\"$SCH\"${TAB}readme-move"
subst+="${NL}throw new AggregateError(failures,\"Actual first-party public receiving and named contracts failed\")${TAB}throw new Error(failures.map((e:any)=>String(e?.message??e)).join(\"\\n---\\n\"))"
subst+="${NL}abstractionOwnershipChecks(repoRoot)${TAB}abstractionOwnershipChecks(repoRoot, { ...(await import(\"$ROOTP/$L/🔍️discovery/📖️source-access/🟦️.ts\")).POLICY_SOURCE_OPERATIONS, readFile: (p: string) => readFileSync(p, \"utf8\") })${TAB}root-surface"
FX="$P/L/🧪️tests/🧫️fixtures/🏭️owned-generator-preview-inventory"
pre="join(contractRoot, \"../🧫️fixtures/🏭️owned-generator-preview-inventory/🔣️.json\")${TAB}\"$FX/🔣️.json\"${TAB}requires-owned-generator-expose"
pre+="${NL}join(contractRoot, \"../🧫️fixtures/🏭️owned-generator-preview-inventory\")${TAB}\"$FX\"${TAB}requires-owned-generator-expose"
OPEN="$P/L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"
extra="fileURLToPath(new URL(\"../../\",import.meta.url))${TAB}\"$ROOTP/$L/\"${NL}readFileSync(join(library,row.owner),\"utf8\")${TAB}readFileSync(row.id===\"partition-opening\"?\"$OPEN\":join(library,row.owner),\"utf8\")"
PL="$L/📦️budget-placeholder"
LIVE=()
for t in 🧱️cargo-transaction-command-source 🧱️fixture-law-ownership 🧱️root-surface-abstraction-law-source 🪟️windows-command-paths 🔬️workspace-contract/📖️taxonomy-loading; do LIVE+=(--live="$TT/$t/🟦️.ts"); done
LIVE+=(--live="$L/🧹️normalization/🧪️tests/💥️generic-stem-collision-resolution/🟦️.ts" --live="$TT/🧰️framework-root-source-topology/🟦️.ts")
FSO=$'cargo-transaction-command-source\nroot-surface-abstraction\ngeneric-stem\nframework-root-source-topology'
MAPX="$L/📦️packages/🟦️typescript/📋️project.json${NL}✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json"
for n in ⚡️din18599 🌬️din16798 🧱️din4108 🪨️en1996; do MAPX+="${NL}✏️s/🔌️plugins/📕️norm/🗿️artifacts/$n/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json"; done
PROOF_PRE="$pre" PROOF_SUBST="$subst" PROOF_SUBST_EXTRA="$extra" PROOF_FS_OVERLAY="$FSO" PROOF_MAP_EXTRA="$MAPX" python3 "$T/🧰️scripts/H166/make-proof.py" "${STAGES[@]}" "${LIVE[@]}" > "$SP/H166/proof-list.txt"
mkdir -p "$AR/.codex" "$AR/$(dirname "$R")"; cp "$SP/H157/stage-1/tree/📋️project.json" "$AR/"; cp .mcp.json "$AR/"; cp .codex/config.toml "$AR/.codex/"; cp "$SP/H157/stage-1/tree/$R" "$AR/$R"
