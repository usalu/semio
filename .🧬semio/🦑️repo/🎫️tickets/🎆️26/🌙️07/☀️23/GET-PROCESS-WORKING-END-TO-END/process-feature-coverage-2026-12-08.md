# Process3D Feature Coverage, 2026-12-08

Read-only audit. No source file, git state or build output was changed. No Rust tests or browser scenarios were executed in this audit.

## Sources and method

- Feature surface: Process3D editor at `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor` (panels, `🎮️commands/*`, placement, history, clipboard, viewer, presence), extension catalogs at `✏️s/🔌️plugins/🏭️process/🧩️extensions/{🔩️metal,🤖️robotic,🧱️concrete,🪵️wood}/🧩️component/🔣️.json`, the hub demo composition, `gen-actions-*.py` and `scenario-update-2026-12-06.md`. The `🧰️framework` tree has no Process3D feature code, only generic references.
- Browser coverage: `process-actions-*.json` step names and `js` text, the runner registrations in `browser-serial-batch.py` and `composite-browser-oracle.py`, and the latest Chrome run in `process-e2e-result-2026-12-07.md` (28 of 29 scenario files pass; `machines-all` fails at step 770 of 806).
- Native coverage: `#[test]` and `#[semio_framework_async_macros::async_test]` functions in the Process3D tree, 554 in total. A first matcher counted only 157 and missed async tests. Matching is by test name and file body.

Verdicts: **Covered** = passing browser step in the 12-07 run plus native test. **Partial** = one side is thin or incomplete. **Native only** / **Browser only** = the other side is missing. **Gap** = neither side, or the run fails.

## Feature table

| # | Area | Feature | Browser scenario (12-07 Chrome) | Native Rust tests (examples) | Verdict |
|---|---|---|---|---|---|
| P1 | Panels | Preview: placement status line (allowed with warning / blocked) | constraints 33/33, place 9/9 | 12 in `📌️panels/👁️preview` (`a_failed_warning_annotates_without_blocking`, `state_reason_is_localized_...`) | Covered (German only native) |
| P2 | Panels | Artifact (document) panel rows | viewer 30/30; vdiag not in run | 8 in `📌️panels/🗿️artifact` | Covered |
| P3 | Panels | Inspection: unit-aware fields, step origin, rule checklist | machines-update 14/14, steps 42/42, constraints 33/33 | 16 in `📌️panels/🔍️inspection` (`a_selected_step_shows_its_origin_outcomes_and_duration`) | Covered |
| P4 | Panels | Inspection: out-of-range parameter diagnostic | none | `out_of_range_parameters_show_a_live_range_diagnostic` | Native only |
| P5 | Panels | Catalogue: `✕`/`⚠` rows, checklist, windowing | panels 13/13, machines-update, constraints | 13 in `📌️panels/🛍️catalogue` | Covered |
| P6 | Panels | Workshop: installable sections, install, installed filter | panels 13/13, machines-update 14/14 | 16 in `📌️panels/🛠️workshop` (incl. contributions) | Covered |
| P7 | Panels | Workshop: remove machine (row menu) | remove-workshop-machine 22/22 | `remove_workshop_machine_action_removes_the_machine`, `delete_machine_*` | Covered |
| P8 | Panels | Packages panel | none | none; `📦️rust` holds only `Cargo.toml` | Nothing to cover (placeholder) |
| P9 | Panels | Timeline / Actions: step list, stepper, eye toggle, selection | steps 42/42, docs 27/27 | `composed_step_timeline_persists_inspector_edits_and_order` | Covered |
| P10 | Panels | History: uncommitted count, checkpoint, checkout, filter | history 32/32, historyedit 32/32; hprobe and history-reference not in run | 8 in `🕰️history-archive-door`; undo tests in `🎮️interaction-behavior` | Covered (filter only in historyedit) |
| P11 | Viewer | Viewer role, drawn canvas, no example picker | viewer 30/30 | viewer unit tests (13) | Covered |
| P12 | Viewer | Viewer copy to clipboard | viewer-copy 19/19 | `viewer_copy_emits_the_complete_ordered_timeline`, `viewer_retained_copy_*` | Covered |
| P13 | Viewer | Viewer close and runtime diagnostics | viewer-close-diagnostic not in runner or run | none | Gap |
| C1 | Commands | Add step | steps A4, history H1, historyedit HE1 | create-step mutation tests, `undo_after_add_step_restores_the_steps_handle` | Covered |
| C2 | Commands | Remove step | steps A12, viewer | delete-step mutation tests | Covered |
| C3 | Commands | Move / reorder by timeline drag | drop-step 10/10 (new), steps, panels | `timeline_drops_resolve_current_step_ids_...`, reorder-steps tests | Covered |
| C4 | Commands | Step cursor and steppers | steps A2-A3, world | cursor 2 tests (`an_unset_cursor_resolves_every_step_...`) | Covered |
| C5 | Commands | Rename step, change stock label | docs, steps | rename-step and change-stock-label tests | Covered |
| C6 | Commands | Enable / disable step | steps A9 | change-step-enabled mutation tests | Covered |
| C7 | Commands | Set stock Box / Cylinder / Sphere | docs 27/27, transfer X10 | stock recipe and replace-stock-solid tests | Covered |
| C8 | Commands | Resize stock | no step asserts a stock resize (responsive resizes the viewport) | resize-stock mutation tests | Native only |
| C9 | Commands | Move stock | none | move-stock mutation tests | Native only |
| C10 | Commands | Undo / redo | steps A5-A7, A12, A15; history | `undo_redo_of_one_edit_on_the_demo_document_is_bounded`; interaction tests | Covered |
| C11 | Commands | Copy / cut / paste steps, keyboard shortcuts | history B2-B3, BK1-BK5 (32/32) | 9 in `📋️clipboard`, incl. `cut_and_paste_are_single_undoable_batches` | Covered |
| C12 | Commands | Select All shortcut | history BK6 | `selectAll` manifest test | Covered |
| C13 | Commands | Sun controls (keyboard increments) | world 86/86 | `toggle_sun_round_trips_...` (4) | Covered |
| C14 | Commands | Camera gestures | world | `renderer_camera_gesture_republishes_the_pose_...` (2) | Covered |
| C15 | Commands | Engagement utilities (Cut / Drill / Attach), face drag | world 86/86 (U-Cut-1..5) | `face_drag_*` (7 in world) | Covered |
| C16 | Commands | Progress and cancellation of load | cancel-load 17/17, load-trace 5/5 | `process_workpiece_progress_exposes_exact_localized_cancellation` | Covered |
| I1 | Import | STEP solid stock (valid) | machines-metal 200/200, machines-concrete 137/137, machines-robotic 200/200, constraints | `malformed_step_reports_the_reader_cause_...`, pane-smoke tests | Covered |
| I2 | Import | STL mesh stock, valid and garbage refused | machines-import 68/68 (I-stl-2, I-stl-4, I-mesh-stl-cut) | `stl_imported_stock_previews_cuts_...` | Covered |
| I3 | Import | OBJ mesh stock, valid and garbage refused | machines-import (I-obj-2, I-obj-4) | `obj_imported_stock_previews_cuts_...` | Covered |
| I4 | Import | Closed GLB, display only | machines-closed-glb 9/9, transfer X18 | `open_glb_remains_displayable_after_reopen_...` | Covered |
| I5 | Import | Document JSON / TXT, valid and garbage refused | transfer X11-X12, machines-import I-json, I-txt | `exported_json_and_txt_documents_import_as_the_same_document`, `invalid_json_and_txt_...` | Covered |
| I6 | Import | Oversized file refused | transfer Foversized-b | size-limit tests | Covered |
| I7 | Export | STEP, OBJ, STL, GLB, document archive | transfer 25/25 (X1-X5) | `export_brep_out_returns_step_text_...`, `exported_cut_stock_reimports_cut_in_every_format` | Covered |
| M1 | Machines | Generic machines: Cut, Drill, Attach | place 9/9, world 86/86, docs 27/27 | `generic_catalog_is_the_localized_geometry_catalog_...` | Covered |
| M2 | Placement | Place capability: arm, ghost, commit one step | place 9/9, world P0-P6, constraints | ghost tests (7 in workpiece) | Covered |
| M3 | Placement | Edge-distance rule ok / warning / blocked; blocked commits nothing | constraints 33/33 | `the_ghost_is_stamped_ok_warning_or_blocked_...`, `edge_distance_matches_the_case_table` | Covered |
| M4 | Placement | Hover latency bound | none | `placement_hover_on_the_demo_with_every_extension_catalog_is_bounded` | Native only |
| M5 | Machines | Metal extension | machines-metal 200/200 | `every_shipped_extension_capability_changes_the_workpiece_volume_as_declared` | Covered |
| M6 | Machines | Concrete extension | machines-concrete 137/137 | contributions tests | Covered |
| M7 | Machines | Robotic extension | machines-robotic 200/200 | contributions tests | Covered |
| M8 | Machines | Wood (Table Saw, Circular Saw, Chain Saw, Band Saw) | machines-update 14/14, remove-workshop 22/22; full wood sweep only in machines-all, which fails | capability-recipes law test | Partial |
| M9 | Machines | Parameter edit in Inspection (clamp, snap) | machines-update, machines-*, history | `committed_parameter_values_clamp_to_the_range_and_snap_to_the_step` | Covered |
| M10 | Machines | All 78 capabilities in one session | machines-all FAILS at 770/806 | none | Gap |
| M11 | Machines | Extension install into a document | panels, docs, remove-workshop | `active_contributions_install_one_section_each`, `a_contribution_supplies_its_catalog` | Covered |
| U1 | Multi-user | Two-peer convergence (concurrent edits) | none | wasm two-peer 4 tests (`conflicting_edits_resolve_identically_on_every_peer`, `a_short_partition_neither_blocks_nor_diverges`) | Native only |
| U2 | Multi-user | Two-human Hub journey | none; "no verdict" on 12-08 | none | Gap |
| U3 | Multi-user | Presence (`👥️presence`) | none | no direct test in `👥️presence`; `presence_owners` plumbing only | Gap |
| U4 | Sharing | Archive / history sharing and restore | transfer X12 | 8 in `🕰️history-archive-door`, 4 in `🚪️archive-door` | Covered |
| L1 | i18n | English / German switch | locale 5/5: checks timeline counter "Schritte" and German sun labels only | `labels_resolve_native_by_default_and_in_german`, `catalog_text_resolves_per_locale`, `rows_render_localized_in_german`, `capability_parameters_and_verdict_render_in_german` | Partial (browser) |
| L2 | i18n | German text for Catalogue, Workshop, Inspection, placement status | none | native only (see L1) | Native only |
| L3 | i18n | Extension catalogs, en and de completeness | n/a | schema tests | Covered: 1,816 localized nodes across 4 catalogs, 0 missing en or de |
| L4 | i18n | Hub demo composition, en and de completeness | n/a | n/a | Covered: 654 en/de pairs |
| L5 | i18n | User-facing error text in German | none | none | Gap (see list below) |
| O1 | Responsive | Desktop, portrait, tablet | responsive 4/4 | default layout reference only | Browser only |
| O2 | Tutorial | Tutorial recording and download | tutorial-recording 12/12 | none | Browser only |
| O3 | Examples | Demo load, navbar picker, reconnect | edited-roundtrip 35/35, reconnect 13/13, docs 27/27 | `every_example_loads_through_the_member_less_archive_door` | Covered |
| O4 | Browser | Firefox BiDi runs of the scenarios | none in 12-07; full Firefox listed as open in the 12-03 report | n/a | Gap |

## Scenario registration and run status

- Run in 12-07 (Chrome), 29 files: 28 pass, `machines-all` fails (806 steps in file, failure at 770).
- Not in the 12-07 run and not registered in either runner: `cdiag`, `cdiag2`, `cdiag3`, `idiag`, `mdiag`, `mexplore`, `open`, `pldiag`, `transferdiag`, `vdiag`, `wu`, `hprobe`, `viewer-close-diagnostic`, and plain `machines` (197 steps).
- `history-reference` is env-gated (`PROCESS_BROWSER_HISTORY_REFERENCE`) and not in the 12-07 run.
- `history-capability` is a runner case name with no `process-actions-history-capability.json` in the ticket. It is gated by `PROCESS_BROWSER_HISTORY_CAPABILITY_SCENARIO`.
- `scenario-update-2026-12-06.md` is stale. Its "No browser run" status and its "Not registered" section predate the 12-07 run, which passed `constraints` 33/33, `remove-workshop-machine` 22/22 and `drop-step` 10/10, and the registration section there is accurate.

## Top 10 gaps

1. **Multi-user journey (U2, U3, U1):** no browser test, and the two-human Hub journey has no verdict on 12-08. Native convergence is covered by 4 two-peer tests only. Presence has no direct test.
2. **machines-all (M10, M8):** fails at step 770 of 806 (`original metadata receiving scope refused`). It is the only scenario that sweeps all 78 capabilities, including the full wood sweep.
3. **Firefox (O4):** no Firefox BiDi run in the latest results.
4. **History capability (P10):** `history-capability` has no scenario file. `history-reference` is env-gated and was not run.
5. **German in the browser (L1, L2):** only the timeline counter and sun labels are checked. Catalogue, Workshop, Inspection and placement German are native-only.
6. **English-only user-facing errors (L5):** `Imported mesh exceeds the document geometry budget` and `Imported stock exceeds the exact B-Rep pack budget` in `🏠️host/🧰️owned/📏️envelope/🦀️.rs` (ValueError literals), `Load a closed solid to add process steps to this display-only mesh.` in `🎮️commands/🪜️step/🦀️.rs` (Fault), and `Step "{}" does not exist.` in the same file.
7. **Unregistered scenarios (P13 and others):** `machines` (197 steps) and 13 diagnostic scenarios are in no runner and not in the 12-07 run.
8. **Out-of-range diagnostic (P4):** native only. No browser step asserts the range message.
9. **Stock resize and move (C8, C9):** native mutation tests only. No browser step.
10. **Responsive and tutorial (O1, O2):** browser only, no native tests for the responsive or tutorial behaviour.

## Notes

- The packages panel (P8) has no behaviour to cover. Its directory holds only a Cargo manifest.
- Native counts are from source matching. The tests were not run in this audit, and no native run for the Process3D tree is recorded for 12-07.
- Diagnostic scenarios (`cdiag*`, `mdiag`, `vdiag`, `wu`, `hprobe`) overlap with the registered scenarios, so their absence from the runner does not remove feature coverage on its own.
