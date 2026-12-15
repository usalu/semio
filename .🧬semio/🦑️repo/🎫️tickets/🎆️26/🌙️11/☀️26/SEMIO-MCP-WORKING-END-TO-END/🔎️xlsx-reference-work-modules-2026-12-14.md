# XLSX reference-work missing modules, 2026-12-14

Blocker: `process.source.unresolved-module array_anchor_revision` in the XLSX reference-work entry point (`✏️editor/🧮️reference-work/🦀️.rs`), which declared six `#[path]` modules whose files exist nowhere (disk, git history, filesystem-wide search).

## Findings and changes

| Module | Used by | Resolution |
|---|---|---|
| `array_anchor_revision` | editor `array-creation-work.rs`, mounted-store tests | Implementation already existed at `✏️editor/🎮️commands/🔖️revision/🦀️.rs` but was never declared. Declared in the commands crate; editor `🦀️.rs` re-exports it from the commands crate; reference-work declaration removed. |
| `snapshot_alias`, `stable_preview`, `ordered_numeric_rows`, `cache_address` | nothing | Declarations removed. |
| `cell_owned_revision` | only `cache-mutation.rs` (orphan, its only caller `successor-address.rs` is undeclared) | Declaration removed together with `cache_mutation`. Files left on disk. The owned-proof design (see ticket notes `xlsx-array-cache-authority-conflict-dec13.md`, `xlsx-owned-absence-design-dec13.md`) is unresolved, so no substitute was invented. |
| `owned_workbook/worksheet/cells/formula_presence` re-export | tests only (`owned-cells-law.rs`) | Files exist in `🧮️workbook-formulas` but need `SheetCellView`, `SheetCellWork::materialized_cell`, `retirement_read` that do not exist. Declaring them gave 7 errors, so reverted; re-export removed. |

Other fixes needed to compile:
- `🧬️mutations/🔢️set-numeric-cells/🔣️.json`: added the missing root semantic descriptor (binaryTag 23, free; tags 2-22 minus 10 used). The directory had been untouched for more than 9 hours.
- `array-command-job.rs`: `ArtifactCommandWorkStep::LiveProgress` does not exist, now `Progress { stage, preview: b"" }`.
- Plugin table window kit: `WindowedEditableTableCell` gained an optional `presentation` (builder method, applied to the input via its existing `presentation`), used by the XLSX edit window.

## Verification

- `repo cargo ... check -p semio-s-artifact-stdio-xlsx-base-reference-work -p ...-commands --keep-going`: clean.
- `check -p semio-s-artifact-stdio-xlsx-base --keep-going`: clean.
- Test targets `owned_revision_laws`, `anchor_loan_laws`, `owned_cells_laws` do not compile: `owned-cells-law.rs` needs the unimplemented owned-cell API (`owned_cells`, `owned_formula_presence`, `SheetCellView`, `materialized_cell`, `reference_work::workbook_source`).
- Tests for `mounted_store`, `editor_laws`, `range_cache_laws` were not run: the run was refused for lack of memory (capacity). Retry later.

Backups of the edited entry files: `🗑️generated/flight67-backup/xlsx-reference-work/`.
