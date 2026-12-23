# Retained groups that are NOT ported (H1e)

None of these files is deleted: they are out of `U/stage.json` `deletes` and stay on disk. They are NOT mounted: each one consumes a replaced identity
(`XlsxCellAddress` with `node_path`/`namespace_uri`/`local_name`, `XlsxCellVacancyAddress`, the positional fields of the array leaves, or
`ArrayCreationPreview`/`ArrayAnchorPlacement`), directly or through a crate that does, and porting them is a redesign of byte-granted resumable
code. Until then the manifest rows that name their crates must stay out (`work/h1-requests.md`, "H1e -> H1f (2)").

So the requirement "unused code keeps compiling" is NOT met for the 243 files below. Restored and compiling-intended (by reading, not built): the other 39.

## Smallest way to keep them compiling (one decision for all groups)
Keep the replaced leaves as kinds of their own beside the new ones:
1. A module `cell_address::positional` with the pre-change `XlsxCellAddress`, `XlsxCellVacancyAddress`, their resolve and constructor functions
   (exact code in `speed/release/1`, cell-address lines 40-90 and 1056-1306; the revision is already the content revision).
2. Leaves `set-positional-cell`, `insert-positional-cell`, `remove-positional-cell` with the old payloads and the old canonical plans
   (`canonical-edit` `set_cell_plan`, `insert_cell_plan`, `remove_cell_plan` of `speed/release/2`), and for G5 `create-positional-array-formula`
   and `set-positional-array-anchor` with their old plans and `ArrayCreationPreview`.
3. Retained files: rename the types they import; the trait impls (`SetCellReplacementSource`, `ReplacementInverseRow`, `NumericInsertionInverse`,
   `NumericRemovalMutation`, `ArrayAnchorMutationSource`) move to the new kinds; `XlsxPreparationRoute::{Insertion,Replacement,Removal}` returns.
Price: five kinds in the roster, mirrors, codecs, grammar and fixtures, all naming cells by position, which the multi-user change removes. The kinds
would not merge concurrent edits. That is why I did not do it without your word.

## G1 retained scalar insert: 30 files, 3836 lines
- `M/🛡️source/📦️packages/🦀️rust`: Cargo.toml 22, 🦀️.rs 20
- `M/🧳️retained-insert`: ♻️numeric-close.rs 113, 🦀️.rs 147, 🧳️numeric-preparation-close.rs 199, 🧳️numeric-preparation.rs 372, 🧷️successor-patch.rs 218
- `M/🧳️retained-insert/↩️inverse-revision`: 🦀️.rs 155
- `M/🧳️retained-insert/💾️cell-backing`: 🦀️.rs 117
- `M/🧳️retained-insert/💾️diff-backing`: 🦀️.rs 153
- `M/🧳️retained-insert/💾️inverse-backing`: 🦀️.rs 84
- `M/🧳️retained-insert/📤️numeric-decision`: 🦀️.rs 265
- `M/🧳️retained-insert/📦️packages/🦀️rust`: Cargo.toml 25, 🦀️.rs 90
- `M/🧳️retained-insert/🔢️numeric-cell`: 🦀️.rs 49
- `M/🧳️retained-insert/🔢️numeric-stage`: 🦀️.rs 183
- `M/🧳️retained-insert/🔢️numeric-text`: 🦀️.rs 126
- `M/🧳️retained-insert/🔤️cell-lexeme`: 🦀️.rs 151
- `M/🧳️retained-insert/🛡️worksheet-authority`: source-location.rs 251, source-revision-controller.rs 50, source-revision-scratch.rs 67, source-revision.rs 204, 🦀️.rs 93
- `M/🧳️retained-insert/🧩️typed-diff`: 🦀️.rs 101
- `M/🧳️retained-insert/🧭️scalar-address`: 🦀️.rs 107
- `M/🧳️retained-insert/🧱️row-source`: 🦀️.rs 121
- `M/🧳️retained-insert/🧵️node-source`: 🦀️.rs 15
- `M/🧳️retained-insert/🧵️path-source`: 🦀️.rs 15
- `M/🧳️retained-insert/🪪️numeric-selection`: 🦀️.rs 108
- `M/🧳️retained-store`: numeric-insert.rs 215

Redesign: the source descriptor is `XlsxCellVacancyAddress {worksheet{node_path,revision}, row, column, placement}`. `InsertCell` now carries
`XlsxCellAddress {part_path, row: XlsxLineId, column: XlsxLineId, revision}`. Needed: resolve lines to the sheetData node path in one step before the
first paid turn and own that path in the cursor; replace the worksheet-revision controller/scratch by the cell content revision; re-quote every
address copy (`XlsxLineId.step` is an optional owned string); build the inverse `RemoveCell` with a line address (allocation in the inverse frame).

## G2 retained SetCell replacement: 45 files, 6314 lines
- `E/🏭️store-preparation`: handback-native.rs 60, selection-native.rs 53, shared-route.rs 99
- `E/🧵️retained-source/🧪️tests/🔬️retained-inverse`: 🦀️.rs 139
- `M/↩️retained-inverse`: cell-source.rs 273, custody.rs 84, drive.rs 271, numeric-replacement-cell.rs 343, numeric-replacement-layout.rs 77, original-direct-cell-value.rs 248, replacement-coordinate.rs 234, replacement-draft.rs 414, replacement-frame.rs 69, replacement-inverse-draft.rs 282, replacement-inverse-frame.rs 155, replacement-original.rs 214, replacement-projection.rs 149, replacement-revision.rs 213, replacement-selection.rs 410, replacement-source-replay.rs 207, replacement-source.rs 151, store-array-membership.rs 201, 🦀️.rs 42
- `M/↩️retained-inverse/📦️packages/🦀️rust`: Cargo.toml 27, 🦀️.rs 74
- `M/↩️retained-inverse/🧪️tests/🧫️fixtures`: direct.json 56, layout.json 84, original.json 90, replacement-coordinates.json 59
- `M/↩️retained-inverse/🧭️rev/📦️packages/🦀️rust`: Cargo.toml 21, 🦀️.rs 5
- `M/🧪️tests/🔬️retained`: 🦀️.rs 164
- `M/🧳️retained-store`: draft-drive.rs 98, equality-drive.rs 86, inverse-views.rs 86, replacement-decision.rs 241, replacement-inverse.rs 151, replacement-preparation.rs 139, replacement-revision.rs 107, revision-frames.rs 33, selection.rs 143, shared-cell-route.rs 43, shared-revision.rs 68
- `M/🧳️retained-store/🧪️tests/🔬️classifier`: 🦀️.rs 124
- `M/🧳️retained-store/🧪️tests/🧫️fixtures`: dispatch.json 27

Redesign: `replacement-coordinate/-draft/-inverse-*/-projection/-selection` walk and copy `address.node_path`, `namespace_uri`, `local_name` field by
field under grants; the inverse frame builds those three vectors itself. All copy quotes, the equality drive and the inverse views change with the
address layout; `SetCell` also gained `formula: Option<XlsxNamedFormula>`, which the replacement must copy, compare and invert.
The live routes of `retained-store` (content type, relationship, calculation) are untouched and compile without these modules.

## G3 retained cell removal: 12 files, 2093 lines
- `M/↩️retained-inverse`: formula-guard.rs 186, remove-decision.rs 202, remove-frame.rs 196, remove-inverse-preparation.rs 148, remove-inverse.rs 201, remove-numeric.rs 344, remove-preparation.rs 229, remove-revision.rs 157, remove-source.rs 210
- `M/↩️retained-inverse/📦️packages/🦀️remove`: Cargo.toml 25, 🦀️.rs 28
- `M/🧳️retained-store`: numeric-remove.rs 167

Redesign: as G2 for the source address, as G1 for the inverse (`InsertCell` with a blank line address and `XlsxCellPlacement`).

## G4 array anchor inverse: 1 files, 162 lines
- `M/🧳️retained-store`: array-anchor-source.rs 162

Port is small (`post: XlsxWorksheetAddress` becomes the area content revision; inverse is `SetArrayAnchor{area, revision, …}`), but its only source
of the forward leaf and post address is G5, so it is left with G5.

## G5 array creation pipeline and everything above it: 155 files, 19237 lines
- `E`: array-anchor-work.rs 177, array-command-job.rs 137, array-creation-publication.rs 213, array-creation-work.rs 246
- `E/🎮️commands`: array-formula-loan.rs 302, array-preview.rs 586, numeric-evaluator.rs 151, numeric-parser-owner.rs 136, numeric-parser-storage.rs 98, numeric-program-ingress.rs 80, numeric-reference-lookup.rs 137, numeric-reference.rs 98, range-expression-work.rs 52, worksheet-work.rs 315
- `E/🎮️commands/📨️wire`: 🦀️.rs 244
- `E/🎮️commands/🔎️lookup`: authority.rs 143, discovery.rs 225, ingress.rs 227, scratch.rs 156, 🦀️.rs 76
- `E/🎮️commands/🔎️lookup/📦️cursor`: 🦀️.rs 2
- `E/🎯️direct-work`: cache.rs 124, ordered-numeric-rows.rs 177, range-reader.rs 228, 🦀️.rs 121
- `E/🎯️direct-work/📦️packages/🦀️rust`: Cargo.toml 24
- `E/🎯️direct-work/🧪️tests`: laws.json 36, laws.schema.json 43, laws.test.mjs 12
- `E/📐️destination-work`: range-destination.rs 188, singleton.rs 66, 🦀️.rs 78
- `E/📐️destination-work/📦️packages/🦀️rust`: Cargo.toml 26
- `E/📖️worksheet-read`: control.rs 356, effect.rs 19, future-birth.rs 182, preview-close.rs 103, revision.rs 338, session.rs 330, worksheet-cursor.rs 178, 🦀️.rs 220
- `E/📖️worksheet-read/📦️packages/🦀️rust`: Cargo.toml 24
- `E/📚️workbook-source`: insertion-lookup.rs 145, workbook-entries.rs 48, workbook-source.rs 213, 🦀️.rs 19
- `E/📚️workbook-source/📦️packages/🦀️rust`: Cargo.toml 25
- `E/📚️workbook-source/🧪️tests/🔬️discovery`: sheets.schema.json 25, sheets.tsv 2, workbook.xml 1, 🦀️.rs 39
- `E/🧩️sparse-apply`: indexed-preflight.rs 135, sparse-preflight-reply.rs 28, sparse-preflight.rs 75, sparse-undo.rs 147, 🦀️.rs 11
- `E/🧩️sparse-apply/📦️packages/🦀️rust`: Cargo.toml 25
- `E/🧪️tests/🔌️mounted-store`: array-command-fixture.rs 425, owned-cells-law.rs 188, retained-source.rs 869, array-command-fixture.rs 425, owned-cells-law.rs 188, retained-source.rs 869
- `E/🧪️tests/🔬️anchor-loan`: cases.json 7, 🦀️.rs 24
- `E/🧪️tests/🔬️owned-cells`: 🦀️.rs 22
- `E/🧪️tests/🔬️owned-revision`: cases.json 6, 🦀️.rs 29
- `E/🧮️reference-work`: anchor-revision.rs 345, array-creation-publication.rs 216, array-range-cache.rs 184, cache-address.rs 225, cache-mutation.rs 111, cache.rs 124, cell-birth.rs 130, cell-control.rs 156, cell-driver.rs 184, cell-owned-birth.rs 130, cell-owned-driver.rs 197, cell-owned-revision.rs 346, cell-owned-work.rs 221, cell-revision.rs 147, formula-cell.rs 59, group-inventory.rs 114, owned-range-cache-update.rs 87, range-cache-authoring.rs 81, range-destination.rs 76, range-destination.schema.json 53, range-destination.tsv 5, selected-formula-observation.rs 100, shared-master.rs 38, shared-preview.rs 30, shared-reference.rs 110, sheet-cells.rs 36, sheet-groups.rs 80, sheet-target.rs 77, singleton-cache-work.rs 64, singleton.rs 94, snapshot-alias.rs 26, stable-preview.rs 90, successor-address.json 24, successor-address.rs 160, successor-address.schema.json 41, workbook-continuation.rs 55, workbook-inventory.rs 57, 🦀️.rs 47
- `E/🧮️reference-work/📦️packages/🦀️rust`: Cargo.toml 29
- `E/🧮️workbook-formulas`: array-workbook-guard.rs 89, formula-cell.rs 59, formula-observation.rs 232, group-inventory.rs 114, owned-cells.rs 3, owned-formula-presence.rs 73, owned-workbook.rs 3, owned-worksheet.rs 3, scope-owner.rs 91, shared-master.rs 38, shared-preview.rs 30, shared-reference.rs 110, sheet-cells.rs 48, sheet-groups.rs 80, sheet-target.rs 78, workbook-continuation.rs 56, workbook-inventory.rs 58, 🦀️.rs 37
- `E/🧮️workbook-formulas/S`: absence-cases.schema.json 65, materialized-view-cases.schema.json 21
- `E/🧮️workbook-formulas/📦️packages/🦀️rust`: Cargo.toml 24
- `E/🧮️workbook-formulas/🧪️tests`: absence-cases.json 23, absence-oracle.py 48, absence-schema.test.ts 19, formula-shapes.tsv 4, materialized-view-cases.json 8, materialized-view-oracle.py 15
- `E/🧮️workbook-formulas/🧪️tests/🔬️worksheet-discovery`: 🦀️.rs 49
- `E/🧵️retained-source`: anchor-original.rs 148, anchor-retirement.rs 121, anchor-slot.rs 118, anchor-staging.rs 159, array-creation-transfer.rs 118, array-publication.rs 322, array-row-wrap.rs 85, insertion-driver.rs 343, insertion-future-birth.rs 188, insertion-revision.rs 259, inverse-address.rs 82, inverse-proved.rs 120, inverse-revision.rs 118, reference-literal.rs 90, reference-membership.rs 153, sparse-diff-plan.rs 180, sparse-diff-source.rs 2, sparse-worksheet-target.rs 71, 🦀️.rs 35
- `E/🧵️retained-source/📦️packages/🦀️rust`: Cargo.toml 34

Root: `canonical-edit` `ArrayCreationPreview` / `ArrayAnchorPlacement` (removed from U's canonical-edit; it took an `XlsxWorksheetAuthority` and the
positional `CreateArrayFormula`). `retained-source` builds on it; `worksheet-read`, `direct-work`, `destination-work`, `workbook-source`,
`workbook-formulas`, `reference-work`, `sparse-apply`, the commands (`lookup`, previews, numeric, wire) and the cell-edit array modules build on
`retained-source`. Redesign: (1) preview over `CreateArrayFormula{area, revision, dynamic, formula: XlsxNamedFormula}`: locate the area and check
`xlsx_area_content_revision` in one step, place the named formula; (2) `inverse-address`/`inverse-revision`/`inverse-proved`: the inverse is no
longer a worksheet address with an incrementally hashed sheet revision but `{area, revision}` of the area after creation; (3)
`reference-work/successor-address`, `cache-address`, `singleton`: build line addresses instead of node-path addresses; (4) re-quote every owner
that holds those values. Most other files here name no changed type and need no change once (1)-(3) exist.

## Tests that stay trimmed with these groups
`E/🧪️tests/🔌️mounted-store/🦀️.rs` (retained laws), `…/🔬️unit/{host-clock,🦀️}.rs` as far as they drive the pipeline, `[[test]]`
`owned_revision_laws`, `anchor_loan_laws`, `owned_cells_laws`, `retained_replacement_native`, the five retained preview laws of
`M/🧪️tests/🔬️array-create`, `M/🧪️tests/🔬️retained`, `retained-store` classifier.
