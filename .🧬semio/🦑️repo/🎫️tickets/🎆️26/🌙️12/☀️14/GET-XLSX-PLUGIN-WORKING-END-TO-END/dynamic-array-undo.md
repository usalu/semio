# Dynamic-array undo and suspected XLSX defects, 2026-12-22

`B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`. All Rust is uncompiled.

## Undo of a dynamic-array creation

**The suspected fault does not exist** (decided from code). `array_anchor_fields` returning `None` for metadata anchors is only read by `project_array_anchor_sources`, which has no caller. `SetArrayAnchor` is not a retained package route (`B/🧬️schema/🧬️mutations/retained-relationship.rs`), so the mounted store applies the inverse through `ColdMutationApplyFactory` -> `set_array_anchor_plan` -> `remove_array_anchor`, which handles the metadata receipt. `ArrayAnchorInverseOwners` (retained transfer, non-dynamic only) is also uncalled by the store.

**A different defect was found and fixed.** Dynamic anchors share one workbook-level metadata record. After a second dynamic array on another sheet reused it, undoing the first creation was refused with "dynamic metadata is referenced by another cell" (the worksheet revision guard does not cover metadata, so nothing else blocked it). Now the shared metadata is kept and only the anchor is removed; unshared metadata is still rolled back exactly (`dynamic-array-metadata.rs`, `canonical-edit/🦀️.rs`). Consequence: undoing both in creation order leaves an unused metadata record.

## Laws added
- `mounted_store` `dynamic_history::mounted_dynamic_array_creation_undoes_and_redoes_with_metadata`: typed `=SEQUENCE(3,2)`, undo, redo, reopen; whole-snapshot equality including parts; Calamine witness.
- `array_mutation_laws` `dynamic_array_creation_undoes_redoes_and_keeps_shared_metadata`: exact restore, redo, and the shared-metadata case.
- Fixture: `B/🧪️tests/🧫️fixtures/↩️dynamic-array-history.json`.
- `array-transaction.rs` existed but was declared in no test target; it is now a module of `mounted_store`.
- `🟦️.ts` `setArrayAnchor` type now declares `metadataCell`/`metadataEdit`.

## Suspicions, settled

| Item | Verdict | Source |
|---|---|---|
| ADDRESS quotes `Sheet1` | Wrong; fix pending | [ADDRESS](https://support.microsoft.com/en-us/office/address-function-d0c26c0d-3991-446b-8de4-ab46431d4f89): `=ADDRESS(1,1,,,"Sheet2")` returns `Sheet2!$A$1`, `"EXCEL SHEET"` is quoted |
| YEARFRAC basis 0, month-end end date | Wrong; fix pending | [OpenDocument 1.3 part 4, 4.11.7 procedure A](https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html); the [`formulas` library](https://raw.githubusercontent.com/vinci1it2000/formulas/master/formulas/functions/date.py) agrees. April 30 is also covered by [MS-OI29500 YEARFRAC](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-oi29500/603d48e1-ab46-48c3-95e0-f9ce750d9623) |
| SUMIF/SUMIFS count booleans | Correct, unchanged | [SUMIFS](https://support.microsoft.com/en-us/office/sumifs-function-c9e748f5-7ea7-455d-9406-611cebce642b): TRUE evaluates to 1, FALSE to 0 (stated for SUMIFS; SUMIF's page is silent) |
| VALUE(TRUE()) = 1 | Not established, unchanged | [VALUE](https://support.microsoft.com/en-us/office/value-function-257d0108-07dc-437d-ae1c-bc2d3953d8c2) covers text only; OpenDocument leaves non-text input implementation-defined |
| BITLSHIFT(1,48) | Not established, unchanged | [BITLSHIFT](https://support.microsoft.com/en-us/office/bitlshift-function-c55bb27e-cacd-4c7c-b258-d80861a03c9c) limits only the inputs; OpenDocument 6.6.3 gives X*2^N |

YEARFRAC caveats: MS-OI29500's prose would give 59/360 rather than 57/360 for a February 28 end date. For a February-end start with a day-31 end date the sources disagree (30 or 31 days); current behaviour (30) is kept. Security functions that share the DAYS360 rule are unchanged, not established either way.

## Oracle
`📕️xlsx/🔮️oracles/🔭️third-party-generators/🧮️calculation-values.py verify` (openpyxl tokenizer, pandas, numpy) replays every VALUE (except the logical), SUBTOTAL and PIVOTBY case; it passed. Registered as `pandas-xlsx-ecma-376-calculate-reference` in `B/🔮️oracles/🔣️.json`. The registry governance test was not validated: running it through `repo tools exec --light bun -- test` fails with "Original parent Script process invocation required".

## Cargo targets
- `semio-s-artifact-stdio-xlsx-base`: `array_mutation_laws`, `mounted_store`, `editor_laws`, `mutation_laws`
- After the pending edits: `semio-s-artifact-stdio-xlsx-base-calculation` `calculation_laws`, `--lib`; `semio-s-artifact-stdio-xlsx-base-shared-formula` `shared_formula_laws`
