# Missing Rust names in the plugins (2026-12-31)

Source: `🗑️generated/names/*.txt` (made by `rust-names.py`), 152 findings, 60 in product code. FEM is left out. Nothing was compiled and nothing on live was written apart from this page and `names-union.tsv`.

## Sum

| | product | test |
|---|---|---|
| mended | 24 | 49 |
| false | 10 | 0 |
| not mended, `energy` and `xlsx` (claimed or being restored) | 21 | 24 |
| not mended, other | 5 | 19 |

False, all for one reason (A): the tool binds `ui::field`, `ui::progress` and `semio_ui_contract::progress` to the typed-copy functions in `🌱️values/📋️copy`. The calls go to the builders, which `semio_ui_contract` re-exports. The tool should learn this. I did not change it.

## Architect editor (B4, done)

`architect-editor-signature-stage`: `command_from_action` is now `(action, &mut args, &mut fault)`. A fault the host hands in is returned and taken, as the other editors do. Live's commands are unchanged. Tests: the existing good-action cases in the new form, and a new law for a bad viewport, missing rows and a handed-in fault. g1-m21's present text of the editor, its unit test and the exchange commands equals live (read over the mesh on 31 December).

The other text's own commands, for the blocker list:

- names: `exportRegistersCsv`, `importRegistersCsvRequest`, `importRegistersCsv`; `ExportProgram {}` without a format and `ImportProgram { payload }` without a file name
- file: `…/🏛️program/…/✏️editor/🦀️.rs` of the architect plugin
- secured text: `~/.local/share/semio/lost-g1-m14-all/files/1798058984784-99d5ec688b44/✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` (g1-m21, 23 December 21:49). No other lost file holds these commands.

The unit test file moved from `architect-names` into this stage, so no file is in two stages.

## Puzzle's product findings

- **Kind catalogs (mended).** The 5d schema was split into its own crate. The editor package did not re-export it and the dispatch package did not depend on it.
- **C1, 2d pdf export (not mended).** `semio-s-artifact-puzzle-2d-pdf-export` is a member of no live workspace (only an old ticket copy names it), so nothing compiles it. It was carved out of the artifact crate but still imports `crate::…`, and it lacks the `stdio-semio-drawing` dependency. To mend it, someone has to decide which workspace owns it. `DrawingSourceTextMetadata` does exist (re-exported from `semio_framework_2d`); my first table said otherwise.
- **`semio_s_artifact_stdio_zip`** is the block exchange package seen from puzzle. Mended in `block-names`, with `pack_json`.

## Tests that need a rewrite, not a value (T)

- **T1, `artifact_retirement_box_close_step`.** It now takes `(slot, body, effect)`: `body` is the most bytes one step may copy (the grant's `maximum_copy_bytes`), `effect` is the admission for physical allocation made from that grant. The same files also call `close_step(grant)` in the old form (1 to 5 places each), so each driver has to be rewritten, and without a compiler I did not do it.
- **T2, `RetainedCloneSourceAdmission::new`.** The projection closure is gone; projection goes through `OriginalSourceProjection`, and the driving loop (`phase`, `next_demand`) changed with it.
- **T3, `admission::bind` and `decode_sqlite_snapshot_record_native`.** The test has to use `decode_sqlite_snapshot_record_receiving`, as the production `🚦️native` leaf does. The result then arrives in an output recipient, so the assertions change too. In block 3d the same applies.
- **T4, `artifact_app_apply_ops` (note).** The test file is in `m11-set-aside` (g1-m11's unfinished work), so I left it. The function now refuses every call ("requires an original retained reduction operation"), so adding the argument would make the test compile and fail: its meaning changes.
- **`canvas::render` (mended).** The new argument is the utility's `options` list. The test renders with no options, so its meaning is unchanged.

## Lost texts

Both lost sets of g1-m14 were searched for the importer, the target and the definitions of every finding. No lost manifest adds a missing dependency. No lost text held anything for the second round (T and U).

- Used: the step geometry mount of `session-delivery` is the author's own lines (g1-m16 and g1-m02). The `cx()` argument in the vcs and architect tests is also what g1-m21's texts have.
- Seen and not taken: a second `pub use …Wfc2dSnapshot` of g1-m20 (live already re-exports it, so it would be defined twice). The `every_declared_action_has_a_handler` tests in the vcs and architect texts of g1-m21, and the `declared_action_law` mount in the imperative text (no missing name; you may want them back). The vcs text is otherwise older than live (no export or import file commands).
- `m11-set-aside-2026-12-31` holds the note test file of `artifact_app_apply_ops`. Named only, not taken.

## Stages

All under `~/.local/share/semio/`, on top of live, never landed. All bases matched live when the union was made (20:00). Sum is the first 16 digits of the SHA-256 over path and SHA-256 of each file in `tree/`.

| stage | files (locks) | sum |
|---|---|---|
| procedural-names-stage | 1 | 06a0672e401960e2 |
| vcs-names-stage | 8 | 681a33d531326e1a |
| sequence-names-stage | 4 (3) | f1d607584ba31115 |
| process-names-stage | 3 (1) | fdeb30b5ac0fdeb7 |
| flow-names-stage | 1 | 3499f29da7737cd1 |
| stdio-names-stage | 18 (2) | 450ec299ad2700f4 |
| draw-names-stage | 2 | 31813ad7db8c860b |
| wfc-names-stage | 1 | ba56b2f6bba64f3b |
| architect-names-stage | 1 | 78df6089fc541314 |
| reasoning-names-stage | 1 | 1ef212283eeacfbf |
| imperative-names-stage | 1 | 9ed9769d3e075c68 |
| dag-names-stage | 1 | 9c9022710d49d645 |
| remodel-names-stage | 2 (1) | 6df598c878f357e8 |
| block-names-stage | 19 (6) | b64ddf08ac8cf145 |
| puzzle-names-stage | 6 (2) | 701c39916828391f |
| trinity-names-stage | 1 | 41a8d600a115969f |
| architect-editor-signature-stage | 2 | 968281525f43dbfb |
| names-shared-locks-stage (after sequence, block, puzzle) | 1 (1) | 571eed4d8289f750 |

`names-in-plugins-union-CHECK-ONLY-stage` holds all 73 files. `names-union.tsv` lists name, workspace and crates for `folders.sh`: 28 rows, 23 workspaces, `-lib` and `-tests` rows apart. The crates come from following `#[path]` mounts. The puzzle 3d history-kit test file is mounted by no `#[path]`, so no row covers it.

## Locks

- Cargo made every changed lock (`lockCorrectionV1`, homes `~/.cargo` and `.cache/f/lock-watch/fetched`, keep `.cache/f/lock-watch/names-ask`), except the two below.
- **remodel:** unjudged. The missing outside package is **`las` 0.11.3**. The staged lock is edited by hand (the new `remodeling-io` line, and the `pack-json` line of `semio-plugin-instance-docs` that Cargo added in other workspaces).
- **`🌎️hub/Cargo.lock`:** unjudged and left as it is. Cargo cannot load the workspace: the member `🧩️compositions/📕️norm/🧩️extensions/📗️eurocode/🗃️apps/🌍️en1997/✏️editor/📦️packages/🦀️rust` does not load. It needs the new lines of the sequence, block and puzzle manifests once that is mended.
- Cargo's text also carries lines that live's locks already lacked (`pack-json` under `semio-plugin-instance-docs`), and drops four stale lines in `✏️s/Cargo.lock`.

## Read, measured, inferred

- **Measured:** `rust-names.py --overlay` over the changed plugins. Left in the mended folders: the findings named above as false or not mended. The locks are Cargo's verdicts.
- **Read:** the verdicts, the histories, the lost texts, the signatures.
- **Inferred:** that the mends compile. The tool judges no types, method calls, macros or trait signatures. The `semio` re-exports of vcs are not findings; without them `io()` would name a missing module.

## Findings

| plugin | name | kind | verdict | mend or reason |
|---|---|---|---|---|
| wfc | `graph` | test | real | mended: three re-exports missing in the tests package (wfc-names) |
| wfc | `panels` | test | real | mended: three re-exports missing in the tests package (wfc-names) |
| wfc | `wfc2d_graph_overlay` | test | real | mended: three re-exports missing in the tests package (wfc-names) |
| procedural | `dwg` | product | real | mended: the dwg and pdf export leaves were mounted in the import tree; moved to the export tree (procedural-names) |
| procedural | `pdf` | product | real | mended: the dwg and pdf export leaves were mounted in the import tree; moved to the export tree (procedural-names) |
| flow | `ui::field (1 arguments, takes 7)` | product | false | same-named function of another module (A) |
| flow | `StepSessionDelivery` | test | real | mended: the existing leaf was not mounted in step geometry (flow-names) |
| vcs | `artifact_app_laws::settle_framework_reserved_admission (2 arguments, takes 3)` | test | real | mended: third argument `<fixture>.cx()` added (the plugin's names stage; architect: signature stage) |
| vcs | `VCS_RECORD_COLUMNS` ×3 | product | real | mended: record helpers moved to `io::table` of the crate that compiles the hubs (vcs-names) |
| vcs | `vcs_record` | product | real | mended: record helpers moved to `io::table` of the crate that compiles the hubs (vcs-names) |
| vcs | `vcs_warning` ×3 | product | real | mended: record helpers moved to `io::table` of the crate that compiles the hubs (vcs-names) |
| vcs | `vcs_from_record` ×2 | product | real | mended: record helpers moved to `io::table` of the crate that compiles the hubs (vcs-names) |
| vcs | `vcs_refused` ×2 | product | real | mended: record helpers moved to `io::table` of the crate that compiles the hubs (vcs-names) |
| sequence | `semio_s_artifact_stdio_semio_table_model` ×2 | product | real | mended: two dependencies missing in the tests crate (sequence-names) |
| sequence | `semio_s_artifact_stdio_semio_value_model` ×2 | product | real | mended: two dependencies missing in the tests crate (sequence-names) |
| sequence | `semio_s_artifact_stdio_semio_table_model` | test | real | mended: two dependencies missing in the tests crate (sequence-names) |
| sequence | `semio_s_artifact_stdio_semio_value_model` | test | real | mended: two dependencies missing in the tests crate (sequence-names) |
| architect | `document::render (2 arguments, takes 3)` | test | real | mended: locale argument added (architect-names) |
| architect | `artifact_app_laws::settle_framework_reserved_admission (2 arguments, takes 3)` | test | real | mended: third argument `<fixture>.cx()` added (the plugin's names stage; architect: signature stage) |
| process | `axis_angle_from_up_to` | test | real | not mended: B1, taken over by the coordinator |
| process | `semio_framework::fill_fault_notice (2 arguments, takes 3)` | product | real | mended: `Locale::En` added, the message is English (process-names) |
| process | `semio_s_artifact_stdio_semio_flow` | test | real | mended: two dev-dependencies missing (process-names) |
| reasoning | `artifact_app_laws::settle_framework_reserved_admission (2 arguments, takes 3)` | test | real | mended: third argument `<fixture>.cx()` added (the plugin's names stage; architect: signature stage) |
| forms | `ui::field (1 arguments, takes 7)` | product | false | same-named function of another module (A) |
| forms | `ui::progress (2 arguments, takes 1)` ×2 | product | false | same-named function of another module (A) |
| layout | `PageDrawingGesture` | product | real | not mended: B3, taken over by the coordinator |
| norm | `deferred` | product | real | not mended: B2, taken over by the coordinator |
| norm | `deferred` | test | real | not mended: B2, taken over by the coordinator |
| norm | `NativeConstructionRefusalScope` | test | real | not mended: B2, taken over by the coordinator |
| norm | `NativeWorkQuoteRefusal` | test | real | not mended: B2, taken over by the coordinator |
| norm | `NativeWorkQuoteRefusalScope` | test | real | not mended: B2, taken over by the coordinator |
| playbook | `semio_ui_contract::progress (2 arguments, takes 1)` | product | false | same-named function of another module (A) |
| imperative | `artifact_app_laws::settle_framework_reserved_admission (2 arguments, takes 3)` | test | real | mended: third argument `<fixture>.cx()` added (the plugin's names stage; architect: signature stage) |
| remodel | `semio_s_artifact_remodel_remodeling_io` | test | real | mended: dev-dependency missing; lock edited by hand, see below (remodel-names) |
| energy | `PreparedRing` | product | real? | not mended: energy files are claimed or changed within the hour (E) |
| energy | `planar_surface_area_m2` | product | real? | not mended: energy files are claimed or changed within the hour (E) |
| energy | `prepare_ring` | product | real? | not mended: energy files are claimed or changed within the hour (E) |
| energy | `try_prepared_sky_diffuse_shading_ratios` | product | real? | not mended: energy files are claimed or changed within the hour (E) |
| energy | `RetainedCloneSource::admission_borrowed (2 arguments, takes 1)` | test | real? | not mended: energy files are claimed or changed within the hour (E) |
| energy | `preflight_retained_diff` | test | real? | not mended: energy files are claimed or changed within the hour (E) |
| energy | `semio_framework_value_snapshot_projection` ×3 | test | real? | not mended: energy files are claimed or changed within the hour (E) |
| energy | `semio_s_artifact_energy_model_native_mutations` | test | real? | not mended: energy files are claimed or changed within the hour (E) |
| energy | `JobPayloadAuthority::admit (3 arguments, takes 4)` | test | real? | not mended: energy files are claimed or changed within the hour (E) |
| energy | `semio_s_artifact_energy_model_session_capture` | product | real? | not mended: energy files are claimed or changed within the hour (E) |
| energy | `semio_s_artifact_energy_model_simulation_plan` | product | real? | not mended: energy files are claimed or changed within the hour (E) |
| energy | `semio_framework_job::drive_step (5 arguments, takes 6)` | test | real? | not mended: energy files are claimed or changed within the hour (E) |
| energy | `semio_framework_value_clone_source_testing` | test | real? | not mended: energy files are claimed or changed within the hour (E) |
| trinity | `semio_ui_contract::field (1 arguments, takes 7)` | product | false | same-named function of another module (A) |
| trinity | `FixtureComposition` | test | real | mended: the type is the crate's own `test_support` (trinity-names) |
| dag | `artifact_app_laws::settle_framework_reserved_admission (2 arguments, takes 3)` | test | real | mended: third argument `<fixture>.cx()` added (the plugin's names stage; architect: signature stage) |
| draw | `scope_geometry` | product | real | mended: the module sent on 30 19:43 was not mounted (draw-names) |
| draw | `canvas::render (11 arguments, takes 12)` | test | real | mended: empty `options` list added; the test renders without utility options, as before (draw-names) |
| stdio | `mutations` ×2 | test | real | mended: the tests package did not re-export `schema::mutations` (stdio-names) |
| stdio | `serde_json` | test | real | mended: dev-dependency missing (stdio-names) |
| stdio | `admission::bind (4 arguments, takes 3)` ×2 | test | real | not mended: T3 |
| stdio | `store::decode_sqlite_snapshot_record_native (6 arguments, takes 7)` ×2 | test | real | not mended: T3 |
| stdio | `semio_s_artifact_stdio_xlsx_base_workbook_selection` | product | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `start` | test | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `writes` | test | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `RetainedWorksheetAppendCandidate` ×3 | test | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `append_roster` | test | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `blank_original` ×3 | test | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `semio_s_artifact_stdio_xlsx_base_workbook_formulas` ×2 | test | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `RetainedWorksheetAppendCustody` | test | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `native_source` | product | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `hyperlink` ×3 | product | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `ArrayPointExclusionCursor` | product | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `XLSX_NUMERIC_BATCH_MAX_CELLS` ×3 | product | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `XLSX_NUMERIC_LEXEME_MAX_BYTES` ×3 | product | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `is_finite_numeric_lexeme` ×3 | product | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `semio_s_artifact_stdio_xlsx_base_shared_formula` | test | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `semio_s_artifact_stdio_xlsx_base_vocabulary` | test | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `PagedArchiveParent::from_command (2 arguments, takes 1)` | test | real? | not mended: xlsx is being restored by its claimants (X) |
| stdio | `semio_framework_artifact_reference` | test | real | mended: dev-dependency missing (stdio-names) |
| stdio | `native_xml_codec` | test | real | not mended: `native_xml_codec` is a private module of the full snapshot file; the writer package does not have it |
| stdio | `artifact_kind` ×2 | product | real | mended: the schema package did not mount `🪪️kind` (stdio-names) |
| stdio | `composite` ×12 | test | real | mended: the tests named `schema::composite`; it is mounted at `schema::mutations::composite` (stdio-names) |
| stdio | `snapshot_read::artifact_retirement_box_close_step (2 arguments, takes 3)` ×3 | test | real | not mended: T1 |
| stdio | `RetainedCloneSourceAdmission::new (3 arguments, takes 2)` | test | real | not mended: T2 |
| stdio | `reads::artifact_retirement_box_close_step (2 arguments, takes 3)` | test | real | not mended: T1 |
| note | `semio_plugin::artifact_app_apply_ops (3 arguments, takes 4)` | test | real | not mended: T4 |
| puzzle | `ui::field (1 arguments, takes 7)` ×4 | product | false | same-named function of another module (A) |
| puzzle | `semio_s_artifact_stdio_semio_drawing` | product | real | not mended: C1, orphan package |
| puzzle | `standards` | product | real | not mended: C1, orphan package |
| puzzle | `kind_catalogs` | product | real | mended: the 5d editor package did not re-export its kind-catalogs schema (puzzle-names) |
| puzzle | `kind_catalogs` | test | real | mended: the 5d editor package did not re-export its kind-catalogs schema (puzzle-names) |
| puzzle | `session` | test | real | not mended: defined nowhere, neither live nor in the lost texts |
| puzzle | `MediaArtifact` ×2 | test | real | mended: the types are exported by `semio_plugin::app` (puzzle-names) |
| puzzle | `MediaArtifactDescriptor` ×2 | test | real | mended: the types are exported by `semio_plugin::app` (puzzle-names) |
| puzzle | `semio_s_artifact_puzzle_5d_kind_catalogs` | product | real | mended: the dispatch package lacked the dependency (puzzle-names) |
| puzzle | `puzzle3d_upsert_catalog_rows` | test | real | not mended: defined nowhere, neither live nor in the lost texts |
| puzzle | `semio_s_artifact_stdio_zip` | product | real | mended: the block exchange package, seen from puzzle (block-names) |
| block | `binary` ×3 | test | real | mended: `use super::*;`, which holds in the snapshot crate and in the artifact crate (block-names) |
| block | `text` ×3 | test | real | mended: `use super::*;`, which holds in the snapshot crate and in the artifact crate (block-names) |
| block | `semio_s_artifact_stdio_semio_drawing` | test | real | mended: dev-dependency missing (block-names) |
| block | `semio_s_artifact_stdio_semio_graph` | test | real | mended: dev-dependency missing (block-names) |
| block | `semio_s_artifact_stdio_semio_kit` | test | real | mended: dev-dependency missing (block-names) |
| block | `semio_s_artifact_stdio_semio_table` | test | real | mended: dev-dependency missing (block-names) |
| block | `schema` ×2 | test | real | mended: `SemioTableSnapshot` lives in the table-model crate (block-names) |
| block | `original_effect` | product | real | not mended: the helper is defined nowhere, neither live nor in the lost texts |
| block | `store::decode_sqlite_snapshot_record_native (5 arguments, takes 7)` | test | real | not mended: T3 |

(E): energy files are claimed or were changed within the hour when first looked at. (X): xlsx is claimed and being restored; `real?` means not judged.
