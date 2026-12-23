# XLSX files the multi-user change unmounts or replaces (2026-12-23)

B = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`, E = `B/✏️editor`, S = `B/🧬️schema`, M = `S/🧬️mutations`.
U = the stage `Z/xlsx-multi-user` as read at 00:55. Read and searched only; nothing compiled or run except the patch dry run. Companion files: `retained-paths-remount.patch`, scratch `P/work/missing-laws.md`.

## Landing notes
**22 files replaced (1,306 lines, deleted by the stage).**

| Replaced | Replacement |
|---|---|
| `M/➕️insert-cells`, `M/🔁️replace-cells`, `M/🧽️clear-cells` (rs, json, schema: 9) | `M/✍️set-cells` |
| `M/🔢️set-numeric-cells` (rs, json, schema, 3 test files: 6) | `M/✍️set-cells` and `M/✍️set-cells/🧪️tests` |
| `M/🧭️canonical-edit/numeric-batch.rs` | plan of `set-cells` |
| `S/🔺️diff/🪡️worksheet-cells/{vacant,numeric,replacement,clear}.rs` | `…/cells.rs` |
| `…/{clear-test.rs, clear-fixture.txt}` | `M/✍️set-cells/🧪️tests` (gaps: M9-M11) |

**240 files stay on disk unchanged and unmounted (30,160 lines).** Earlier notes say 243 (31,642): three `mounted-store` files were listed twice.

| Group | Files | Lines |
|---|---|---|
| G1 retained scalar insert | 30 | 3,836 |
| G2 retained SetCell replacement | 45 | 6,314 |
| G3 retained cell removal | 12 | 2,093 |
| G4 array anchor inverse source | 1 | 162 |
| G5 array creation pipeline and above | 152 | 17,755 |

They do not compile: each consumes a replaced identity (`XlsxCellAddress` with `node_path`/`namespace_uri`/`local_name`, `XlsxCellVacancyAddress`, the positional fields of the array leaves, `ArrayCreationPreview`/`ArrayAnchorPlacement`), directly or through a crate that does, and porting them is a redesign (`retained-paths-porting-task.md`).

Also left unused, not in the 240: `M/🪢️kinds/array-anchor-inverse.rs` (58), `E/🧪️tests/🔌️mounted-store/mounted-fixture.rs` (90, only the three removed targets used it), `B/🧪️tests/🧫️fixtures/🧭️shared-cell-route/🔣️.json` (42), `M/🧭️cell-vacancy-address/🔣️.json`. Broken and still to act on: `E/🎮️commands/🔖️revision` (296 + 22) and `M/🧮️recalculation/⚡️bulk-caches/🦀️.rs` (36, replaced by `🧾️settle`), see Reach.

"Unchanged" holds against the live tree only in part: integration-8 and the speed stage hold newer versions of about 50 of the 240, and U itself holds edited copies of `retained-insert/🔢️numeric-cell/🦀️.rs`, `retained-insert/🧱️row-source/🦀️.rs` and `retained-inverse/numeric-replacement-cell.rs` (in `U/stage.json` `bases`).

## Code of the 333 candidates that runs today
The other candidate groups (array pipeline, retained insert/replace/remove, numeric batch writer, viewport index) are not executed (`retained-paths-status.md`; a name search from non-candidate code found no contrary call, only trait impls and type names).

### Addressing and revision (12 files, all under S)
No progress or cancel existed on any of these calls: they are synchronous before and after.

| File | Reached today, live / integration-8 | Mounted in U | Used in U, or what replaced the use |
|---|---|---|---|
| `💡️inferences/🧭️cell-address/🧭️worksheet-identity` | `…/cell-address/🦀️.rs:681` / `:680`, from `E/🦀️.rs:599`, `E/automatic-spill.rs:49` | yes | used: `xlsx_worksheet_address` |
| `…/🧭️worksheet-output` | `:686` / `:685` | yes | used: same |
| `…/💾️scratch-selection` | through the address cursor | yes | used by the cursor |
| `…/🔤️shared-string-index` | `:149` / `:148`, every cell revision (`E/🦀️.rs:607,704`) | yes | cursor remains; the product's cell revision is now `cell_content_revision` (`:266`), shared strings read by text |
| `…/🔤️shared-string-table` | `:227` / `:226` | yes | same |
| `🗣️vocabulary/🧭️revision/🧷️original-poll` | `cell-address/🦀️.rs:803` / `:802` | yes | cursor only |
| `…/🌿️stable-traversal`, `📚️frame-pages`, `🧭️stable-address` | inside the revision module | yes | unchanged internals |
| `…/insertion.rs` | `M/🧭️canonical-edit/🦀️.rs:509` / `:497`, `S/🔺️diff/🦀️.rs:252` | yes | used by `worksheet-edit`; the preview's `revision_target` is gone with the preview |
| `…/replacement.rs` | inside the revision module | yes | unchanged internals |
| `…/removal.rs` | undo of an array formula, `canonical-edit:622,625` / `:610,613` | yes | no product call left; replaced, see below |

`removal.rs` replacement, `set_array_anchor_plan` (`canonical-edit:321`): stale target refused by `resolve_xlsx_array_area(area, revision)` (`:322`) instead of hashing a view without the anchor; then `array anchor identity has changed` (`:348`), `… XML has changed` (`:371`), `… metadata has changed` (`:373`) as before. Cold plan, no progress or cancel before or after.

Shared-string refusal: `shared string index N is outside the table`; stale cell: `cell-conflict`, "cell S!r,c changed before this draft was applied".

### Bulk kinds (the 22 files)
Live: only `set-numeric-cells` is declared (`M/🦀️.rs:170,331`, text codec `:79,118`), no editor authors it. Integration-8: paste, cut and clear author all four (`E/📋️clipboard/🦀️.rs:438,445,458,464`), recalculation authors `replace-cells` (`⚡️bulk-caches:15-18`), `E/🎨️cell-format/🦀️.rs:359` reads `insert-cells`. Import (`📑️delimited`) and replace all (`🔎️find`) author none of them, neither before nor in U.

| Function | Replacement in U | Progress | Cancel | Refusals and messages |
|---|---|---|---|---|
| paste, cut, clear | `write_cells` -> one `set-cells` per chunk (`E/📋️clipboard/🦀️.rs:410-430`) | none before, none now (one synchronous command) | none before, none now | locked and partial-array refusals unchanged. **Differs:** a refused chunk used to fall back to per-cell edits; now the gesture fails as a whole (`SetCells::authored` errors are English only; `stdio.xlsx.clipboard-refused` has no text). New: a gesture too large for the hub is refused with an en/de message (`xlsx_admit_gesture`) |
| exact numbers | `XlsxCellWrite::Number` keeps the spelling | - | - | `a cell number must be finite` |
| formula results | `🧮️recalculation/🧾️settle` -> `UpdateFormulaResults` | unchanged (inside recalculation) | unchanged | - |
| pasted blank cells inherit formats | `cell-format:371-376` reads `SetCells` and takes only places that were blank | - | - | - |

Whether `set-cells` accepts every cell the per-cell fallback accepted is covered by `a_batch_writes_every_cell_exactly_as_set_cell_does` (unnumbered, styled, rich, shared and one-cell array cells); not run.

## Laws
59 lost law functions: **18 replaced, 23 covered only the old path, 18 missing** (12 specifications M1-M12). Also, `formula_cache_laws` (`📕️xlsx/🧪️tests/🔬️formula-cache-laws`: `imported_formula_caches_survive_unrelated_edits_and_dependents_recalculate`, `manual_calculation_clears_stale_caches_without_enabling_automatic_calculation`) is ported by H1d and mounted; it is not counted as lost. The 12 `nodePath` conformance rows are rewritten (H1d). `insertion_history_inputs_preserve_identity_and_reject_forged_namespace` was renamed to `…_keep_the_address_and_reject_a_forged_worksheet` and is not counted.

R = replaced, O = only the old path, M = missing. "Still in product" refers to the behaviour.

### With the 240 unmounted files (33)
| Law (file under E unless said) | Behaviour | Still in product | Result |
|---|---|---|---|
| `original scalar source ownership…` (`🎯️direct-work/🧪️tests/laws.test.mjs`, `laws.json`, schema) | call order inside the direct reference cursor | no | O, the cursor is unmounted (the bun test still runs and reads a file that stays) |
| `ordered_entries_are_held_until_acknowledged…` (`📚️workbook-source/…/discovery`, `sheets.tsv`) | sheet entries in order past other elements | yes (sheet list); hold/acknowledge no | M1 |
| `invalid_workbook_namespace_is_refused` (same, `workbook.xml`) | unrelated namespace refused | yes | M2 |
| `worksheet_worker_retains_and_closes…`, `…resumes_and_materializes…` (`mounted-store/retained-source.rs`) | resumable address over a held read | no | O, addresses resolve in one call |
| `worksheet_command_owner_closes_with_its_read…`, `…delivers_and_retires_the_original_preview` | preview ownership | no | O |
| `worksheet_command_owner_authors_the_original_creation_row` | array creation makes the missing row | yes | R `array_creation_matches_independent_group_and_undoes` (`M/🧪️tests/🔬️array-create`); unusual rows M3 |
| `…cancels_during_original_anchor_input`, `…cancels_the_original_insertion_revision` | cancelling array creation leaves the workbook | yes | R `registered_array_cancel_preserves_workbook_and_allows_identical_retry` (`mounted-store/cancellation.rs`) |
| `worksheet_creation_work_drives…to_emission_and_closes` | command creates the array | yes | R `mounted_xlsx_array_creation_reopens_with_exact_range` |
| `singleton_reference_cache_is_source_bound_and_retired` | cache of the preview | no | O |
| `original_anchor_loan_refuses_foreign_owner…` (`anchor-loan`, `cases.json`) | ownership loan | no | O |
| `original_held_cell_absence_and_paid_handback` (`owned-cells`) | ownership handback | no | O |
| `staged_worksheet_revision_matches_canonical_creation`, `canceled_revision_returns_original_owners` (`owned-revision`, `cases.json`) | staged sheet digest | no | O (2) |
| `rectangle_relation_matches_neutral_vectors` (`reference-work/range-destination.rs`, `.tsv`, schema) | destination shape of the preview | no; broadcast is `a_scalar_array_formula_broadcasts_to_the_rectangle` | O |
| `physical_formula_observations_match_neutral_cases` (`workbook-formulas/formula-observation.rs`, `formula-shapes.tsv`) | what counts as a formula | yes | M4 |
| `a_foreign_cell_or_missing_path_is_refused` (same) | foreign worksheet refused | yes | M5 |
| `worksheet_cursor_resolves_neutral_sheet_order` (`workbook-formulas/…/worksheet-discovery`, `sheets.txt`) | sheet order | yes | M1 |
| `issued_array_inverse_revision_closes…` (`retained-source/…/retained-inverse`) | hashed inverse revision | no | O, inverse carries area content revision |
| `formula absence cases conform…`, `selected-cell view cases conform…` (`workbook-formulas/…/absence-schema.test.ts`, 2 schemas, 2 case files, 2 oracles) | fixtures of the old cursors | no | O (2; the bun test still runs) |
| `reconstructed_change_returns_exact_original` (`M/🧪️tests/🔬️retained`) | exact undo | yes | R `every_demo_kind_satisfies_the_inverse_sum_law`, `set-cells` laws |
| `authored_shared_string_revision_matches_independent_xml` | revision of a shared string | yes | R `addresses_carry_the_content_revisions` (+ `cell-address/🧪️tests/🐍️.py`) |
| `authored_noop_…`, `reconstructed_noop_has_empty_inverse` | unchanged write | yes | M6 (2) |
| `authored_shared_original_…`, `reconstructed_shared_original_restores_exact_index_and_xml` | undo over a shared string | yes | M7 (2) |
| `unclaimed_inverse_…`, `unclaimed_shared_inverse_uses_original_factory` | retained factory hand-over | no | O (2) |
| `routed_preparation_fits_original_body` | size bound of the routed preparation | yes (three live routes) | M8 |
| `native_source_classifies_and_retires_shared_cell_routes` (`retained-store/🧪️tests/🔬️classifier`, `dispatch.json`, shared-cell-route fixture) | route of a retained SetCell | no | O |

Retained-inverse fixtures `direct|layout|original|replacement-coordinates.json`: old path only.

### With the 22 deleted files (9)
| Law | Result |
|---|---|
| `clear_removes_rows_and_restores_exactly` | R `blank_and_filled_places_are_written_and_cleared_in_one_batch` |
| `clear_rejects_duplicate_out_of_order_or_absent_cells` | M9 |
| `styled_cells_and_non_cell_children_survive_clear_and_inverse` | M10 (the style part is `a_styled_blank_cell_is_written_like_a_missing_one…`) |
| `implicit_cells_are_refused` | R, reversed on purpose: written (`a_batch_writes_every_cell…`) |
| `shared_formula_cells_are_refused` | R, reversed: written as `set-cell` does (same law) |
| `clear_rejects_a_batch_over_the_declared_bound` | R `a_gesture_of_a_hundred_thousand_numbers_fits_one_hub_batch` (chunked) |
| `array_formula_cells_are_refused` | M11 |
| `ordinary_formula_and_literal_clear_with_exact_inverse` | R `blank_and_filled_places…` |
| `numeric_batch_preserves_lexemes_and_exact_inverse` (+ `cases.json`, `numeric-batch.json`) | M12 (spelling kept is in `blank_and_filled_places…`; refused spellings are not) |

### Trimmed from files that stay (13)
| Law | Result |
|---|---|
| `special_formula_xml_uses_scalar_fallback` | R `…is_written_by_the_batch_and_restored_exactly` |
| `mounted_xlsx_retained_lookup_returns_original_cancelled_read` | O |
| `sparse_row_insertion_…_stales_prior_vacancies` | R `…_and_prior_blank_addresses` |
| `worksheet_root_lookup_matches_named_cell_address` | R `worksheet_root_lookup_refuses_what_it_cannot_name` |
| `a_vacancy_stays_valid_until…` | R `a_blank_address_stays_valid_until…` |
| `retained_formula_validation_charges_whitespace_before_vacancy` | R `has_formula_content` laws (`vocabulary/🧪️tests/text.rs`), `retained_array_validation_has_one_unit_parity…` |
| `retained_vacancy_records_cell_and_absent_row_slots`, `…selects_first_matching_empty_row`, `retained_row_selection_matches_cold_creation` | M3 (3) |
| `retained_vacancy_preserves_canonical_sheet_data_proof` | M5 |
| `every_bulk_kind_round_trips…` | R `set-cells` laws (`undone`: inverse, text, binary) |
| `retained_array_worker_uses_editor_admission` (strict, transitional) | O (2): the job type is not registered |

### Removed by the speed stage, against integration-8 (4)
`a_session_never_answers_for_another_revision` R (the session takes no revision; window laws in `🧪️tests/🔬️performance`). `one_unit_pinned_worksheet_revision_resumes_shared_string_lookup`, `worksheet_revision_keeps_the_canonical_fnv_stream`, `worksheet_address_retains_malformed_attribute_and_shared_string_semantics`: O (3, resumable revision stream).

U took older copies of the speed performance tests; `Z/speed/tree` `planning.rs` and `window.rs` were still changing and hold laws U lacks. That is a merge matter, not a removal.

### Test targets
Removed: `owned_revision_laws`, `anchor_loan_laws`, `owned_cells_laws` (xlsx-base), `retained_replacement_native` (mutations), `shared_cell_route_native` (retained-store).

## Reach
| Place | Searched | Result |
|---|---|---|
| Module mounts (`#[path]`, `include!`) in the XLSX artifact | every U file | none resolves into the 240 |
| Cargo dependencies, `[workspace.dependencies]`, members | every U manifest | no row names one of the 13 crates |
| Source names (types, module paths) | every U file | hits below |
| Editor/plugin registrations, commands, tool jobs | three editors, commands | `create-array-formula` is the bounded reducer under `xlsx_native_work`; no registration names an unmounted job |
| Cargo features, macros | manifests, attribute search | none gates or generates them |
| wasm and native targets | same manifests | same crates; nothing extra |
| Retained trait impls in kept code (`set-cell`, `remove-cell`, `kinds/cells.rs`, dispatch, retained routes) | U | removed in U; put back by the patch |
| Generated schema index | framework | `…/🗂️schema-document-index/✏️s/🔌️plugins/🗄️stdio.json:1476-1477` names the two `workbook-formulas` schemas. Files stay, entries stay valid: nothing to do, no patch row |
| Space Home fixture `🔀️xlsx-dependency/🔣️.json` | U | 11 names removed; patch puts them back |
| Lock files `🌎️hub/Cargo.lock`, `✏️s/Cargo.lock`, `📕️xlsx/Cargo.lock` | live | still list the crates: regenerate with `repo cargo` after landing, else the home dependency test disagrees with its fixture |
| Hub, other plugins, oracles, scripts | repo search (rs, ts, toml, json, py, proto, graphql) | none. `procedural` has its own `retained-source`; `snapshot-refresh` test uses the `direct-work` path as a text fixture only |

Still naming something unmounted or replaced in U (requests in `P/work/h1-requests.md`):

| Where | What | Do |
|---|---|---|
| `E/🎮️commands/🔖️revision/🦀️.rs:6,17`; member row `📕️xlsx/Cargo.toml:11` | imports `commands::retained_source` and `worksheet_work`, which U removed; a workspace member, so the workspace build fails | take the member row out (the patch regenerated afterwards puts it back) |
| `M/🧮️recalculation/⚡️bulk-caches/🦀️.rs` | removed leaves; nothing mounts it | add to the stage's `deletes` |
| `E/🧮️range-cache/prepare.rs:9,14` | `destination_work`, `worksheet_source` | nothing: not mounted, already dead in the live tree |

## Remount patch
`retained-paths-remount.patch`, `patch -p1` from the repository root, on the stage state of 00:55: 21 files, +280 / -3. It restores workspace members, dependency rows, `[[test]]` entries, module mounts and re-exports, the Home names, and the retained trait impls, `retained_source` adapter and dispatch variants in kept code.
Proof on a scratch copy: `patch -p1 --dry-run` exit 0, 21 files, no fuzz, offset or reject; applying the hunks in memory gives the computed files (21/21); in every manifest and the Home list the rows naming the 13 crates equal the earlier rows, no earlier dependency or member is missing.
**The result does not compile** (old identities). Not restored: `cell_address` re-exports (they named functions that no longer exist), the `canonical-edit` preview, the trimmed test bodies, the `use xlsx_cell_vacancy_address` lines. The restored blocks sit at the end of their files, not at their old lines. Speed or later edits of these files may move the context: regenerate or merge then.
The array `work:` registration and its archives: `retained-paths-porting-task.md`.
