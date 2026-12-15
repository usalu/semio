# XLSX reference-work stale modules, 14 December 2026

Source admission failed with `unresolved-module array_anchor_revision` because the reference-work root declared six `#[path]` modules whose files do not exist: `anchor-revision.rs`, `snapshot-alias.rs`, `stable-preview.rs`, `ordered-numeric-rows.rs`, `cell-owned-revision.rs` and `cache-address.rs`.

## Where each one went

| Module | Finding | Action |
| --- | --- | --- |
| `array_anchor_revision` | Moved by 96fec9c850d0 to `✏️editor/🎮️commands/🔖️revision/🦀️.rs`. It uses only the commands crate's `retained_source` and `worksheet_work`, so the commands crate owns it. The commands root never declared it. | Declared in the commands root. Editor root `pub use` removed. `array-creation-work.rs`, `retained-source.rs` and `array-command-fixture.rs` import it from `semio_s_artifact_stdio_xlsx_base_commands`. |
| `snapshot_alias`, `stable_preview`, `ordered_numeric_rows`, `cache_address` | No file, no definition and no user anywhere in the XLSX tree or in git history of this directory. | Declarations deleted. |
| `cell_owned_revision` | No definition anywhere. Only `cache-mutation.rs` used `OwnedCellRevisionOutput` and `OwnedRevisionAuthority`. It demanded formula absence at the address the canonical update requires to be a formula (see `xlsx-array-cache-authority-conflict-dec13.md`). | `CacheMutationBuilder<'a>` now binds the published staged `cell_revision::CellRevisionOutput<'a>`, the same proof `successor-address.rs` already passes to it. Identity is the insertion proof and singleton destination addresses plus the revision hash. Declaration deleted. |

`successor-address.rs` (already written against `CacheMutationBuilder<'a>`) is now declared as `successor_address`.

## Not touched

The root still re-exports `owned_workbook`, `owned_worksheet`, `owned_cells` and `owned_formula_presence` from workbook-formulas, which is another worker's open slice.
