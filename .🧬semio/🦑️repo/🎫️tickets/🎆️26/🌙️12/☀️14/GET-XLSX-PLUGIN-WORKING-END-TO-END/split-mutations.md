# Split of xlsx-base-mutations and xlsx-base-vocabulary, 2026-12-22

Stage `/private/tmp/claude-501/s/738254330466/scratchpad/split-mutations` (`tree/`, `base/`, `registration.md`), made on integration-7 over live. **Nothing was compiled.** Scripts:
`split-mutations-tools/` (`all.sh` regenerates the stage and reruns every check).

## Crates (library closure, the admission's counter)

Target: at most 196 608 bytes, 24 files, 3 000 lines.

| Crate `semio-s-artifact-stdio-xlsx-base-…` | Bytes | Files | Lines |
|---|---|---|---|
| `vocabulary` | 148629 | 16 | 2783 |
| `array-anchor` | 47513 | 6 | 907 |
| `formula` | 47059 | 4 | 1155 |
| `cell-formats` | 89143 | 4 | 1717 |
| `line-edit` | 85766 | 7 | 1668 |
| `mutations` | 192677 | 23 | 2871 |
| `drawings` | 92323 | 6 | 1617 |
| `data-region` | 110347 | 19 | 2259 |
| `sheet-annotations` | 55596 | 5 | 1047 |
| `canonical-edit` | 174835 | 22 | 2624 |
| `mutation-plan` | 8336 | 2 | 151 |

Before: mutations 793 877 bytes, 71 files, 13 662 lines; vocabulary 4 843 lines.

## Moved modules

Files stay where they were. Paths below are under `🧬️mutations` or `🗣️vocabulary`.

| Crate | Modules |
|---|---|
| `mutation-plan` | `XlsxPlan<I>`, `modified_parts`, `root_edits_diff` (new `🧾️plan/🦀️.rs`), `calculation_properties` |
| `canonical-edit` | `canonical_edit`; leaves set/insert/remove cell, numeric cells, shared strings, array formulas and anchor, shared formula, sheets, reference places; `CanonicalInverse` |
| `data-region` | `data_region` (new `headers.rs`: the reading half of `table-headers.rs`); table, filter and row-order leaves |
| `line-edit` | `line_edit`, insert and delete lines |
| `cell-formats` | `set_sheet_layout`, `set_cell_formats` |
| `drawings` | `drawings`, `set_sheet_drawing`, `set_document_settings`, `add_sheet_parts` |
| `sheet-annotations` | `annotations`, `set_annotation`, `sheet_rules`, `set_sheet_rules` |
| `formula` | `formula` and its three submodules |
| `array-anchor` | `array_anchor`, `array_anchor_{lexemes,backing,funding,input}` |

Layering: plan, then canonical-edit, line-edit and cell-formats side by side; data-region (uses canonical-edit);
drawings and sheet-annotations (use data-region; annotations also cell-formats); the aggregate on top. No cycle in the
manifest graph.

## What changed beyond imports, visibility and module lines

The aggregate enum, `recalculation`, the codecs and every trait impl for `XlsxMutation` must stay together (orphan rule), and
leaves could not name the enum from below. Therefore:

- Every `impl … XlsxMutation …` block moved verbatim from its leaf file to `🧬️mutations/🪢️kinds/*.rs`.
- Planning returns `XlsxPlan<Leaf>` or `XlsxPlan<CanonicalInverse>`; in the moved files `XlsxMutation::V(x)` became `x` or
  `CanonicalInverse::V(x)`. The aggregate lifts them (derived `From` impls, plus one for `CanonicalInverse`).
- Builders that return mutations moved to `kinds/builders.rs`: `plan_{full,array}_calculation_on_load`, `xlsx_line_mutation`,
  `moved_annotation_mutations` (was `annotations::moved`), `sheet_rule_transfer_mutations` (was `sheet_rules::transfer_mutations`),
  `sheet_rules_mutation` (was `sheet_rules::replace`).
- `set_array_anchor::inverse_transfer` is now `array_anchor_inverse`.
- `line_edit` requests calculation through `plan_full_calculation` and `SetCalculationProperties::plan`.
- Tests of set-sheet-layout, set-cell-formats, line-edit and calculation-properties build `XlsxMutation`, so the aggregate mounts
  them; the data-region and sheet-rules tests stayed with their crates.

A compile fix that integration-7 makes inside one of the moved `impl` blocks must be repeated in `kinds/`: the 3-way merge of the
leaf file will conflict there. `generate.py` can simply be rerun on the fixed integration-7 instead.

## Import changes outside the new crates

Rewritten by `rewrite.py` in editor, viewer, strict, transitional, io, tests and the affected manifests (all in `tree/`):
moved items are imported from their owning crate, without re-exports. `recalculation::ArrayCreationPreview` and
`ArrayAnchorPlacement` come from `canonical-edit`, `xlsx_breaks_table_header` from `data_region::headers`,
`vocabulary::formula` and `vocabulary::array_anchor*` from their crates.

## Checks

`compile-rules-check.py` on integration-7 plus this stage: only the three `xlsx-base` limit rows (split-base's task); its
mirror and leaf rules pass. New manifests are not in live, so it does not measure them: `measure.ts` does, on a mirror.
rustfmt parses every staged `.rs`, the manifests parse as TOML.

## Doubts

- Uncompiled. Likeliest failures: a name a moved file took from the old root's glob, a private item used across the new crate
  border, a trait import. Scripted checks for the first two found nothing but explained false positives.
- The aggregate keeps about 26 % room on bytes and 28 % on lines; new mutations add impls there.
- Aggregate dev-only targets (`retained_replacement_native`, unit and law tests) are rewritten but unchecked by any test run.
- Source authority and mutation authority generators were not run; leaf sources stay in the same folders, as
  `replace-cells` already compiles from `worksheet-cells`.
- `formula` has a dev-dependency back edge: vocabulary's `worksheet_text_laws` uses `formula::content`.
