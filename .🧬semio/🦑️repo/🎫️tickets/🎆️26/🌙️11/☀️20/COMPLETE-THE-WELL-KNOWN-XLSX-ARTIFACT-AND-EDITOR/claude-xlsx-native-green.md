# XLSX native test gate (status: PARTIAL, blocked by a concurrent framework edit)

All runs through the repo MCP cargo tool (configuration prototype, store shared, parallelism 4, language en), manifest `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml`.

## Changes
- Source boundary of `semio-s-artifact-stdio-xlsx-base`: the sheet rename/remove rewrite tests, the shared-formula fixture tests and their helpers moved from `base/✏️editor/🧪️tests/🔬️unit` into `base/🧬️schema/🧬️mutations/🧪️tests/🔬️unit` (owner of the code under test). Base now passes the boundary and compiles.
- Source boundary of `semio-s-artifact-stdio-xlsx-base-model` (33 of 32 files after the shared-formula module): the shared-formula unit test file is no longer mounted in the model lib; it is mounted by the `model_laws` integration target of the umbrella crate (`🧪️tests/🔬️model-laws/🦀️.rs`) over the public API. Model lib is back at 32 files.
- `mutation_laws` compile fixes (87 errors): `fixture`, `opc_layer` (module and `with_demo_entries`) and `SetRelationship::of` made `pub` (already test/testkit-gated for the fixture); unit file imports `ColdDiffAlgebra`, `ColdMutationDiff`, `ColdMutation`, `XlsxCell`, `XlsxWorkbook`, `construction`, `XmlAttr`; `decode_xlsx` is reached through the base crate (`io::import::deserializers`); edit-rules test imports the xlsx `opc_layer` (it imported the docx one), `ToValue`, and finds parts by path instead of the private `PartRole`.
- Shared-formula group test expected 5 `"shared"` markers; the fixture has two groups (C1:D1 and B2:B5) = 6. Corrected.
- Fixtures realigned with the shipped semantics (HEAD display/parse inverse law and recalculation):
  - `✍️unchanged-cell-draft`: literal-text drafts are spelled as displayed (`'00123`, `'true`, `'=2+2`, `''literal`, `'`).
  - `🧬️canonical-xml-save`: editing A1 now also refreshes the dependent C1 cache (198.5); expected sheet XML and calamine values updated, `natural_file_route...` test now asserts the two emitted `SetCell`s (the edit and the C1 cache) instead of a sole edit.
- The edit-rules rename test already passes unchanged: its fixture has no formula referencing the renamed sheet, so rename emits exactly one `RenameSheet`.

## Results (cargo MCP, `-- -q`, exit code of the cargo tool call)
| Command (package, target) | Exit | Result |
|---|---|---|
| `-p semio-s-artifact-stdio-xlsx-base-model --lib` | 0 | 9 passed (after moving the shared-formula test out of the lib) |
| `-p semio-s-artifact-stdio-xlsx --test mutation_laws` (before the last test-expectation fix) | 101 | 35 passed, 1 failed (`a_cache_only_recalculation_keeps_the_shared_group_intact`, expected 5 vs actual 6; fixed afterwards, not yet re-run) |
| `-p semio-s-artifact-stdio-xlsx-base --lib` (latest) | 101 | 45 passed, 3 failed: `natural_file_route_preserves_canonical_xlsx_xml_and_reopens`, `german_grid_localizes_axes_without_rewriting_column_coordinates`, `neutral_sparse_blank_and_formula_cases_render_as_real_editable_grids`; all three fail identically in the UI test arena close (`UI arena descendants remain borrowed at lifetime closure`, `ui-contract-values/🧪️fixture/🦀️.rs:39`) after their own assertions passed. Cause not yet isolated (candidates: leaked UI values from the editable-table render with the full-sheet row/column totals, or process-wide retirement handbacks shared across parallel tests). Next step: run these three with `-- --test-threads=1` and individually. |
| `-p semio-s-artifact-stdio-xlsx-strict --lib` | 101 | not compiled: `semio-framework-job` (`SPAWN_RETRY_PULLS`), then `semio-plugin-abi` (`crate::wasip2` in the uncommitted `🔌️plugin/🚪️io` `pure`/`guest-fault` mounts) broken by another agent's in-flight framework edits |
| `-p semio-s-artifact-stdio-xlsx-transitional --lib` | not run | same blocker |
| `-p semio-s-artifact-stdio-xlsx --test model_laws --test mutation_laws` (final) | 101 | blocked by `semio-plugin-abi` (same blocker) |

## Not yet verified
- After the fixture and test-expectation edits: base `--lib` (in particular `unchanged_cell_drafts_preserve_types_and_cached_values` and `natural_file_route...` expectations beyond the arena failure), `mutation_laws` after the group-count fix, `model_laws` with the mounted shared-formula tests, strict, transitional.
- Transitional inlinings (`🧬️schema/🏗️construction`, viewer unit tests): left as is, boundary not re-measured.

## Update
- `-p semio-s-artifact-stdio-xlsx-base --lib -- -q --test-threads=1`: exit 101, 45 passed, 3 failed (same three, same arena-close error). Parallel test execution is therefore not the cause; the coordinator reports the grid extent was meanwhile reduced from the whole sheet to used range +50 rows/+10 columns, the likely cause. That run still used the whole-sheet extent.
- Cargo runs are on hold at the coordinator's request (wasm link in progress). Pending after the hold: base, mutation_laws, model_laws, strict, transitional, transitional boundary re-measure.

## Final runs (hold released; all via cargo MCP, prototype/shared/4/en)
| Command | Exit | Result |
|---|---|---|
| `test -p semio-s-artifact-stdio-xlsx-base --lib -- -q` | 101 | 45 passed, 3 failed (the 3 arena-close failures; still with the reduced grid extent, so the extent was not the cause) |
| `test -p semio-s-artifact-stdio-xlsx --test model_laws --test mutation_laws -- -q` | 0 | model_laws 31 passed, mutation_laws 36 passed |
| `test -p semio-s-artifact-stdio-xlsx-strict --lib -- -q` | 101 | 21 passed, 3 failed: `strict_grid_binds_blank_cell_creation...` (arena close, same as base); `new_workbook_provides_an_editable_sheet...` (expected 1 mutation, now 2: formula insert + cache; test updated, not re-run); `paged_natural_route_refuses_a_transitional_workbook...` (`controlled retirement abandoned before terminal-empty`, framework retirement in the paged decoder after a refusal; not investigated) |
| `test -p semio-s-artifact-stdio-xlsx-transitional --lib -- -q` | 101 | process aborted (SIGTRAP) in `media_in_of_the_small_budget_workbook_completes_under_the_interactive_grant` (`actor inline return requires actual same-Source observation and controlled owner retirement`, thread-local panic on drop); `new_workbook_provides...` failed like strict (test updated, not re-run). Crate compiled, so the source boundary holds with the current inlinings. |

## Open
- Arena-close failures (base 3, strict 1; transitional grid test presumably the same): all arena-admitted tests that render the editable grid fail at fixture close with leftover borrowed UI values; viewer (read-only) tests pass. Not caused by test threading nor grid extent. Suspect framework fixture drain (`ui-contract-values/🧪️fixture/🦀️.rs` `close`, bounded `close_ui_value_page_with_grant(1, 4096)` loop) versus values owned by editable-input bindings, or xlsx `cell_arguments` not using the contract's `ui.fixed-capacity` convention. Needs a framework owner or an isolating run.
- Retirement panics in strict paged-open and transitional media-in: framework controlled-retirement, unverified relation to XLSX code.
- Transitional inlinings left as is.
