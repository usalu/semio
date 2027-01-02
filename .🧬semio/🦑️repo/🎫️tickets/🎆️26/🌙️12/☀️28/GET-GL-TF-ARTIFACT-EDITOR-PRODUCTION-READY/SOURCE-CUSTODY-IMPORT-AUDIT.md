# Native source custody import

The current `host-ports/🟦️.tsx:11` imports `sourceDisplayPayload` from `🛡️source-custody/🟦️.ts`, which is absent. Its only current UI call is line 902: it transforms each drawing-topology anchor payload when the model has a native source, before its primitive fields are used in placement and cut decisions. `readBrepAssembly` at lines 238–277 and `readBrepModel` at 280–292 distinguish native source bytes from decoded display topology; preserving that separation is part of the call contract. No definition of the helper was found in the current UI TypeScript tree.

The five available `.cache/w` source snapshots contain the same import and call, but none contains the imported module. No authoritative implementation was recovered from those snapshots; the earlier HEAD query did not complete, so its status is unverified. An identity helper or guessing which fields to strip would change custody semantics and is not justified by this evidence. No source was edited and no build was started.

## Owner and contract follow-up

`repo claim who` reported no holder for the missing path or caller, but also reported 6,470 pending stale claims; `repo claim list` returned no claims with the same stale condition. These results do not establish that no peer is editing them. A narrow scan of December 27–29 ticket Markdown found no owner or implementation schedule for the exact helper. It remained absent at this inspection.

The imported `Payload` type at `🎬️scene/📐️math/🧊️brep/🟦️.ts:132` contains version, edges and six optional analytic descriptors. The call at `host-ports/🟦️.tsx:902` uses the helper only for a native-source model; lines 903–911 immediately route those descriptors into placed-cut fields, while lines 918–922 later draw the anchor edges. This establishes that display data and analytic eligibility are both affected, but does not specify which properties the helper should retain. The five current source snapshots have the same new call; no previous inline mapping or direct helper-specific test was recovered. Therefore neither the exact transformation nor implementation imminence is established by these observations.

## Whole assembly proof import drift

In the current `🔪️solid-cut/🧩️placed/🟦️.ts:25,765–780`, `proveWholeAssemblyParts` is called only after disjoint candidate bounds and is expected to return a truthy iterable of `SeparatedAssemblyPart` owners, later mapped to `{node, path, topology}` retained anchors for paired native sources. Current `separation.ts` has no such export. Its `proveAssemblySeparation` at 176–210 instead returns `Promise<boolean>`; substituting the name directly is not type- or behavior-equivalent because the caller needs owner data.

The native coordinate contract uses each authenticated stock part topology in its own local frame and transforms each cutter by inverse stock world matrix times cutter world matrix, encoded as the 3×4 array in `relativePlacement` (lines 66–69, 171–172, 193–198). Whole separation corroborates all parts, accounts for source/display budgets and rechecks stock and cutter custody after async proofs; the sibling `proveSeparatedAssemblyParts` additionally proves parts against siblings and returns retained owners plus a `current` guard, which is a different contract.

The full current UI TypeScript search found no definition of `proveWholeAssemblyParts`; five available `.cache/w` captures contain only the boolean whole helper and the partial helper, not the requested export. Thus no exact previously tested implementation of this new owner-returning contract was recovered. The earlier linker receipt covered the former named interface and cannot establish the present contract. No source was changed or test run.

### Restoration

The live module now returns decoded display edges and version while the native source retains authority for signed solid decisions. This follows the current consumer's separation of native/paired proof operands from display anchors. The neutral fixture verifies both display versions, all six analytic hint fields, and preservation of the decoded edge storage against Ajv (`20270101T072633202Z-12987-aap5lp`). The actual React/R3F surface suite without a custody alias passed 31 cases (`20270101T072633207Z-12988-3ddsx2`). The 2,644-module canonical distribution run removed the custody and whole-assembly errors and exposed the independent missing texture file encoding export. Repository entry `g1-m10-1131` is resolved.
