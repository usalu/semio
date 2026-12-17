# Process3D workspace gate, 2026-12-14

Status: NOT green. `cargo test --workspace --no-fail-fast` (RUST_MIN_STACK=67108864, RUST_TEST_THREADS=1) was run only per target; the full-workspace run stopped in `process3d_stock_edit` earlier. `process3d_presence` and `process3d_tutorial` are unverified.

## Per target (last observed)
| target | result | note |
|---|---|---|
| process3d_editor_unit | pass 25/25 | fixed by another agent |
| process3d_bearbeiten_pane_smoke | pass 17/17 | composition test rewritten to machine/capability adds on a 1.0 m stock |
| process3d_stock_edit | pass 13/13 | `pose_value` returns Option |
| process3d_panels_artifact, _catalogue, _inspection | pass | tree sections opened via tree_windows; fitting-step helpers |
| process3d_production_and_clipboard | pass 22/22 | dependency-closure clipboard design |
| process3d_example_archive_door | pass 4/4 | |
| process3d_interaction_behavior | 39/40 | `routed_pass_uses_two_clicks...`: routed footprint missing from the hover preview, cause not found |
| process3d_history_archive_door | 4/8 | stall-detector fix written (fuel-based progress mark), not yet re-run |
| process3d_panels_workshop | 13/44 | all installs of the four shipped extensions fail, see blocker 1 |
| process3d_undo_latency (incl. placement_latency) | 1/4 | robotic extension missing, same blocker |
| process3d_presence, process3d_tutorial | unverified | |

## Root causes and fixes
- cncRouter `bore` refuses the default 3 m stock: shared helpers in the harness (`add_fitting_step`, `narrow_stock`, `add_drill_step`, `render_open`) use chainSaw `roughCut` or narrow the stock.
- Serde-faithful derive: `MeasureRecipe` needs `rename_all_fields = "camelCase"`; metal extension JSON recipe keys were snake_case and are now camelCase.
- DSL enum tags are kebab-case (`mild-steel`, `fresh-concrete`); workshop tests use a `dsl_material` helper.
- `beam.face.00` matched the stock fields: `is_canonical_face_index` added.
- History archive stall: the poll-based stall detector keyed on `completed`, which only moves per finished operation; long fold/decode phases looked stalled after 64 polls. `ActiveDocumentArchiveLoad.stepped_fuel` now tallies fuel spent by hydration steps and `document_archive_progress_mark` feeds the detector. Test: `progress_mark_laws` with `fixtures/progress-mark/🔣️.json`.

## Blockers
1. Shipped extension descriptors total 591 750 bytes compact (about 680 000 on the wire), above `CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES` (512 KiB). `installable_contributions` drops the last entry (robotic), giving the "3 vs 4" assertion and the missing ghost in placement tests. Raising the cap to 1 MiB made every install exceed the fixture turn bound, so it was reverted. The descriptors (growing localization data owned by other agents) must shrink, or the host must deliver contributions in smaller sets.
2. Routed-pass hover preview (`routed_ghost_json`) not shown in the interaction test.

## Changed files
Harness, tests and fixtures under the process3d editor, `MeasureRecipe` derive attribute, `is_canonical_face_index` in kit, metal extension JSON, document-archive-load, maintenance ladder and plugin-app-impl in the framework plugin crate, and gate scripts `p3d-workspace-gate.sh`, `p3d-target-gate.sh`.

## Update 05:20
- Gate scripts now delegate to `p3d-repo-gate.sh` (`repo cargo --store=shared --configuration=prototype`); no private target dir remains.
- Every rerun since 04:47 ended with ENOSPC inside the shared rust cache image (`.cache/b/r/m`, 18 GiB): it filled again within minutes of the coordinator freeing 14 GiB (32 MiB free at 05:19, `repo cargo` wants 8 GiB headroom). `history_archive_door`, `interaction_behavior`, `process3d_presence`, `process3d_tutorial` and the full workspace are therefore still unverified.
- The temporary `DBGROUTE` debug line is still in `routed_ghost_json` (editor `placement` file) for the routed-pass preview investigation; remove it once that is resolved.

## Update 06:48
- After the image grew to 27 GiB the run (history_archive_door, interaction_behavior, tutorial, presence) failed again at 06:47 with ENOSPC: the image was at 31 MiB free with build dirs pe2c3c 12 GiB, pf851a 6.0 GiB, p0e337 4.5 GiB, d 1.4 GiB; mine (pe89b5) was 31 MiB when it started failing. Other agents' configurations occupy the space; nothing of mine was running before this.
- Still unverified: history_archive_door stall fix, routed-pass preview, tutorial, presence, full workspace.

## Update 07:20
- Four more attempts (06:59, 07:12, 07:18) ended in ENOSPC in the shared rust image `.cache/b/r/m` (27 GiB, already above its 24 GiB grow target; `repo doctor --grow` ran once and had nothing to grow). It is at 10 GiB free when a run starts and full (32 MiB) within about 6 minutes, because the live lanes of other agents (pe2c3c, pf851a, p0e337) and my own lane compile concurrently.
- Not verified: history_archive_door stall fix, routed-pass preview (DBGROUTE still present in `routed_ghost_json`), tutorial, presence, full workspace. A run needs the image to itself for one cold build (about 8 GiB for the prototype configuration) or a larger image.

## Update 12:15
- Disk is no longer the blocker (shared image 40 GiB, 35 GiB free). The run at `--parallelism=1` waited 15 min for grant growth and ended with `NOT RUN (capacity)`: the compiler broker refused `semio_s_artifact_process_process3d_document_records` because it needs an estimated 2769 MiB while the parent memory grant allows 2048 MiB (host 5.3-6.6 GB available on a 16 GB machine; port 6022 never listened). No code was judged wrong; nothing compiled or ran.
- `repo cargo` has no option to size the grant. Remedies named by the broker: a fleet worker, a larger active grant, or a smaller compiler unit (split `process3d_document_records`, which fits the source-size split already under way).
- Unverified until that unit compiles: history_archive_door stall fix, routed-pass preview (DBGROUTE still in `routed_ghost_json`), tutorial, presence, full workspace.
