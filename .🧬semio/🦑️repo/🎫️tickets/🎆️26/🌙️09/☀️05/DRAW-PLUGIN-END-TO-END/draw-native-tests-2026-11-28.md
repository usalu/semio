# Draw native tests (2026-11-28)

Steps run serially, one capacity request at a time; green means `test result: ok` with more than zero tests.

## Step (a) editor-tests + editor-tests-2 (2026-11-29 02:53)

| crate | passed | failed | verdict | log |
| --- | --- | --- | --- | --- |
| editor-tests + editor-tests-2 | 0 | 0 | compile error | `🗑️generated/g28-cmb6-r2-a1.txt` |
- `editor-tests + editor-tests-2` compile: `could not compile`

## Step (a) rerun editor-tests + editor-tests-2 (2026-11-29 03:47)

| crate | passed | failed | verdict | log |
| --- | --- | --- | --- | --- |
| editor-tests + editor-tests-2 | 0 | 0 | compile error | `🗑️generated/g28-a2-r1-a1.txt` |
- `editor-tests + editor-tests-2` compile: `error[E0283]`

## Step (a) rerun editor-tests + editor-tests-2 (2026-11-29 05:10)

| crate | passed | failed | verdict | log |
| --- | --- | --- | --- | --- |
| editor-tests + editor-tests-2 | 0 | 0 | compile error | `🗑️generated/g28-a3-r1-a1.txt` |
- `editor-tests + editor-tests-2` compile: `error[E0433]`

## Check round 1 (2026-11-29 05:33)

Log: `🗑️generated/g28-chk1-r1-a*.txt`

Result: errors.

- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:252:22`
- `error[E0308]: mismatched types` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:256:17`
- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:273:22`
- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:296:18`
- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:321:18`
- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:329:18`
- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:370:22`
- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:380:22`
- `error[E0308]: mismatched types` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:400:17`
- `error[E0308]: mismatched types` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:406:17`
- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:420:22`
- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:427:22`
- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:442:22`
- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:455:22`
- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:462:22`
- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:469:22`
- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:479:22`
- `error[E0599]: no method named `with_args` found for opaque type `impl Future<Output = CommandDefinition>` in the current scope` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs:486:22`
- `error[E0560]: struct `semio_s_artifact_draw_drawing_editor_commands::import_image::ImportImage` has no field named `index`` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧪️tests/🥣️companion/././../../📥️import-image/🧵️publication/🧪️tests/🦀️.rs:40:788`
- could not compile `semio-s-artifact-draw-drawing`
- could not compile `semio-s-artifact-draw-drawing-editor-commands-tests`

### Check round 1 analysis (corrected, written 2026-11-29 05:36)

- Draw-owned, fixed: `semio-s-artifact-draw-drawing-editor-commands-tests` `import-image/publication/tests` built `ImportImage { .., index: None }`; the field is `insert_index` (declared in `import-image/🦀️.rs`). Test updated.
- Retracted: my earlier diagnosis that the builders' async migration broke every manifest was wrong. `CommandDefinition::use_when` was already `async` at HEAD, `ActionDefinition::use_when` is sync and only Draw calls `use_when` on a command. The coordinator made `CommandDefinition::use_when` sync; the 18 manifest errors in `semio-s-artifact-draw-drawing` (`editor/🛂️manifest/🦀️.rs` lines 252-462, `E0599 with_args on opaque Future`, `E0308`) are re-checked in round 2.

## Check round 2 (2026-11-29 06:12)

Log: `🗑️generated/g28-chk2-r1-a*.txt`

Result: errors.

- `error[E0423]: expected value, found struct `NoConfig`` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🥣️companion/../🔬️unit/⌨️command-laws/🦀️.rs:109:60`
- `error[E0277]: the trait bound `HistoryView: std::default::Default` is not satisfied` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🥣️companion/../🔬️unit/⌨️command-laws/🦀️.rs:108:50`
- `error[E0277]: `semio_plugin::Emit<DrawingMutation>` doesn't implement `std::fmt::Debug`` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🥣️companion/../🔬️unit/⌨️command-laws/🦀️.rs:111:88`
- `error[E0283]: type annotations needed` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🍰️companion-2/../../🎮️commands/📤️export-document/🧵️export/🧪️tests/🔬️unit/🦀️.rs:119:10`
- `error[E0283]: type annotations needed` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🍰️companion-2/../../🎮️commands/📤️export-document/🧵️export/🧪️tests/🔬️unit/🦀️.rs:254:14`
- `error[E0283]: type annotations needed` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🍰️companion-2/../../🎮️commands/📤️export-document/🧵️export/🧪️tests/🔬️unit/🦀️.rs:336:18`
- could not compile `semio-s-artifact-draw-drawing-editor-tests`
- could not compile `semio-s-artifact-draw-drawing-editor-tests-2`

## Check round 3 (2026-11-29 06:30)

Log: `🗑️generated/g28-chk3-r1-a*.txt`

Result: errors.

- `error[E0283]: type annotations needed` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🍰️companion-2/../../🎮️commands/📤️export-document/🧵️export/🧪️tests/🔬️unit/🦀️.rs:124:17`
- `error[E0283]: type annotations needed` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🍰️companion-2/../../🎮️commands/📤️export-document/🧵️export/🧪️tests/🔬️unit/🦀️.rs:256:21`
- `error[E0283]: type annotations needed` at `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🍰️companion-2/../../🎮️commands/📤️export-document/🧵️export/🧪️tests/🔬️unit/🦀️.rs:338:25`
- could not compile `semio-s-artifact-draw-drawing-editor-tests-2`

## Check round 4 (2026-11-29 06:49)

Log: `🗑️generated/g28-chk4-r1-a*.txt`

Result: clean.

## Check round 5 (2026-11-29 07:08)

Log: `🗑️generated/g28-chk5-r1-a*.txt`

Result: clean.

Unit cache: no `unit:*` lines in the log
Summary: `[repo cargo] units: 808 in total, 0 local hits, 0 fetched from the fleet (0 served from the lane seed), 808 compiled here, 0 offloaded to other machines, 0 build scripts served`
Host store refused: 0

## Step (a) rerun editor-tests + editor-tests-2 (2026-11-29 07:55)

| crate | passed | failed | verdict | log |
| --- | --- | --- | --- | --- |
| editor-tests + editor-tests-2 | 124 | 9 | FAILED | `🗑️generated/g28-a5-r1-a1.txt` |
- `editor-tests + editor-tests-2` `unit_tests::canvas_laws::catalogue_panel_lists_boolean_operations`: `thread 'unit_tests::canvas_laws::catalogue_panel_lists_boolean_operations' (17427424) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🥣️companion/../🔬️unit/🖼️canvas-laws/🦀️.rs:45:5:
assertion failed: json.contains("Boolean union")`
- `editor-tests + editor-tests-2` `unit_tests::canvas_laws::layers_panel_lists_default_layer`: `thread 'unit_tests::canvas_laws::layers_panel_lists_default_layer' (17428134) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🥣️companion/../🔬️unit/🖼️canvas-laws/🦀️.rs:36:5:
assertion failed: json.contains("drawing-play-layers.add.path")`
- `editor-tests + editor-tests-2` `unit_tests::window_laws::drawing_labels_translate_panels_in_german`: `thread 'unit_tests::window_laws::drawing_labels_translate_panels_in_german' (17434520) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🥣️companion/../🔬️unit/🪟️window-laws/🦀️.rs:54:5:
assertion failed: layers_json.contains("Ebenen hier ablegen")`
- `editor-tests + editor-tests-2` `unit_tests::window_laws::eight_concurrently_admitted_nudges_all_settle_and_move_eight_steps`: `thread 'unit_tests::window_laws::eight_concurrently_admitted_nudges_all_settle_and_move_eight_steps' (17435051) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🥣️companion/../🔬️unit/🪟️window-laws/🦀️.rs:149:233:
eight concurrent nudges settle: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, origin: App, code: FaultCode("app.message"), severity:`
- `editor-tests + editor-tests-2` `unit_tests::canvas_laws::export_document_downloads_png_dxf_and_dwg_with_their_own_media_types`: `thread 'unit_tests::canvas_laws::export_document_downloads_png_dxf_and_dwg_with_their_own_media_types' (17427428) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🥣️companion/../🔬️unit/🖼️canvas-laws/🦀️.rs:217:9:
dxf magic: [48, 10, 83, 69, 67, 84, 73, 79, 78, 10, 50, 10, 72, 69, 65, 68]`
- `editor-tests + editor-tests-2` `export_work_tests::original_export_read_returns_under_exact_physical_grants`: `thread 'export_work_tests::original_export_read_returns_under_exact_physical_grants' (17480133) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🍰️companion-2/../../🎮️commands/📤️export-document/🧵️export/🧪️tests/🔬️unit/🦀️.rs:175:5:
assertion failed: returned.is_none() && issuer.returned_snapshot_read_count() == 0`
- `editor-tests + editor-tests-2` `unit_tests_2::envelope_laws::drawing_envelope_accepts_edits_without_assets`: `thread 'unit_tests_2::envelope_laws::drawing_envelope_accepts_edits_without_assets' (17480153) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🍰️companion-2/../🔬️unit-2/✉️envelope-laws/🦀️.rs:70:5:
assertion `left == right` failed`
- `editor-tests + editor-tests-2` `unit_tests_2::envelope_laws::drawing_live_envelope_submit_recursive_clone_swap_displaced_store_and_exact_ack_succeed`: `thread 'unit_tests_2::envelope_laws::drawing_live_envelope_submit_recursive_clone_swap_displaced_store_and_exact_ack_succeed' (17480156) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🍰️companion-2/../🔬️unit-2/✉️envelope-laws/🦀️.rs:82:5:
assertion `left == right` failed: valid retained Drawing load refusal: None`
- `editor-tests + editor-tests-2` `unit_tests_2::envelope_laws::drawing_live_initializer_candidate_container_commit_ack_cancel_stale_preserve_last_valid_and_exact_handle`: `thread 'unit_tests_2::envelope_laws::drawing_live_initializer_candidate_container_commit_ack_cancel_stale_preserve_last_valid_and_exact_handle' (17480169) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🍰️companion-2/../🔬️unit-2/✉️envelope-laws/🦀️.rs:129:5:
assertion `left == right` failed: valid staged Drawing load refusal: None`
- `editor-tests + editor-tests-2` envelope fault: `[TRACE] Drawing live envelope load faulted: None`

Unit cache: no `unit:*` lines in the log
Summary: `[repo cargo] units: 1009 in total, 137 local hits, 4 fetched from the fleet (0 served from the lane seed), 868 compiled here, 0 offloaded to other machines, 0 build scripts served`
Host store refused: 0

### Step (a) analysis (written 2026-11-29 07:56)

Both window ownership tests passed (`set_mutation_wire_is_the_flat_tagged_record`, `drawing_canvas_window_ownership_runtime_isolates_reloads_and_restores_exact_instances`), and so did `archive_load_tests::demo_then_blank_example_load_settles_two_consecutive_replacements` (dtb29). Nine failures remain (124 passed):
- `export_document_downloads_png_dxf_and_dwg_...`: observation only: the DXF bytes start `0\nSECTION`, the test expects `  0\nSECTION`; owner: IO agent. My one-line edit to `🖼️canvas-laws/🦀️.rs` was reverted (2026-11-29 07:57).
- `drawing_envelope_accepts_edits_without_assets` and two live envelope laws: load ends `Fault` with no recorded refusal (`artifact_store_replacement_refusal` is `None`); the `[DEBUG]` lines of the framework worker-session admission work are in the same log. Cause under analysis (see below).
- `eight_concurrently_admitted_nudges...`: `registered fixture preparation receipt grant exceeds its original caller authority` (UNPROVEN attribution to the framework `artifact_app_laws` fixture; owner: tools agent).
- `layers_panel_lists_default_layer`, `catalogue_panel_lists_boolean_operations`, `drawing_labels_translate_panels_in_german`: rendered panel JSON lacks `drawing-play-layers.add.path`, `Boolean union`, `Ebenen hier ablegen`; not yet analysed.
- `export_work_tests::original_export_read_returns_under_exact_physical_grants`: `returned.is_none() && issuer.returned_snapshot_read_count() == 0` at `export/tests/unit:175`; not yet analysed.

### Envelope fault without a cause: where it is lost (written 2026-11-29 07:58)

Shown from source, not yet by a run:
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/📨️envelope-decode-and-ingress/🦀️.rs:261`: the decode job matches the worker outcome as `Fault{..}|Complete{..}` and maps both to `ClosingFault`; the `Fault` payload is dropped and nothing else stores a cause. `poll()` (same file, line 298) then returns `Fault` from the state alone, and `Complete` without a cancel also returns `Fault` (line 299).
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/🚪️ingress/🦀️.rs:516` `artifact_store_replacement_refusal` reads only `store_replacement_jobs`; a decode job that faulted before any replacement exists has no refusal there, and line 307 / 495 also return `Fault` with no cause. This is why all 7 `[TRACE]` lines print `None`.
- Which branch the envelope-with-edit hits (worker `Fault` versus `Complete` without a completion ticket, line 258-261) is NOT yet proven. Proof needs one run with `A2_OUT=1` (the existing debug at line 257 prints the outcome kind) over `unit_tests_2::envelope_laws`; not run yet, it waits behind the driver's queue.
- Fix is production code (frozen): keep the worker's fault in the decode job and have the refusal accessor read it. No patch file written yet because the `JobOutcomeView::Fault` payload type was not located.

### Patch prepared, not applied (written 2026-11-29 08:01)

`envelope-decode-fault-cause.patch` (ticket folder; `git apply --check -p1` clean from the repo root, nothing applied). It keeps the cause of an envelope decode `Fault` and makes `artifact_store_replacement_refusal` return it:
- `📨️envelope-decode-and-ingress/🦀️.rs`: new `ArtifactEnvelopeDecodeRefusal` (`WorkerFault { detail_bytes }` from `JobOutcomeView::Fault { detail, .. }` whose payload is `&RetainedJobPayload`, `CompletedWithoutTicket`, `SourceRejected` for the `rejected(...)` constructor), a `refusal` field set at the worker outcome match (line 261), and `refusal_fault()`.
- `ingress/🦀️.rs` (CRLF file): `artifact_store_replacement_refusal` falls back to the decode job's `refusal_fault()` when no replacement job refused.
Step (a2) runs the envelope laws with `A2_OUT=1`, so the `[DEBUG] a2 outcome` line names the branch (fault, complete, ...) that the edit-bearing envelope hits.

### Worker admission laws: package (written 2026-11-29 08:01)

The file `🔌️plugin/👷️job/🚪️session/🫴️refusal/🧪️tests/🦀️.rs` is mounted by `🔌️plugin/🏛️ownership/🧱️owner/🦀️.rs:6` (`pub mod reserved_job_session`, tests module `original_refused_source_tests`), so the package is `semio-plugin-ownership` in workspace `🧰️framework`, not `semio-plugin-job`. Step (a3) in the driver runs `eight_pending_worker_admissions_on_one_source...` and `a_second_pending_worker_is_admitted...` there, after (a2).

### Step (b) partial (written 2026-11-29 09:34)

- `semio-s-artifact-draw-drawing-write`: 8 passed, 4 failed (log `🗑️generated/g28-d-dd-write-r1-a1.txt`): `drawing_owned_cad_text_and_json_routes_emit_independently_readable_bytes` and `drawing_owned_serializer_original_routes` (`export/owned/tests/🦀️.rs:142`), `original_export_blocked_font_reservation_returns_to_the_same_caller` (`export/owned/tests/font/🦀️.rs:20`, `assertion failed: returned.is_none() && issuer.returned_snapshot_read_count() == 0`), `drawing_compressed_png_original_funding` (`write/🦀️.rs:48`, `assertion failed: owner.terminal_is_empty()`). IO agent.
- `semio-s-artifact-draw-drawing-editor-io-commands`: NOT RUN. Stopped at 2026-11-29 09:34 on the coordinator's instruction (it held a 3500 MB capacity reservation while the component driver waited); its partial log is `🗑️generated/g28-d-dd-editor-io-commands-r1-a1.txt`, no result in it.
- Editor lib: not run. The driver is held (killed by PID) until the coordinator says resume; resume with `python3 native-driver-2026-11-28.py --from-a2` (runs (a2), (a2w), (a3), (c), (d); the editor lib and io-commands of (b) are then still owed).
- Caveat: the framework files under `♻️retirement/🎮️controlled`, `✨️derive/🧬️retained-clone`, `🧵️job/🏭️construction`, `📥️staging/🚪️ingress`, `runtime-command` and `mounted-run-and-pump` changed 08:32-08:59 by someone else, so the step (a)/(b) results for returned reads and envelope laws may predate a fix or a new break. `envelope-decode-fault-cause.patch` was re-checked at 09:5x: still applies (`git apply --check`).

### Source snapshot mode: not usable for `repo cargo` here (written 2026-11-29 12:05)

With `SEMIO_SOURCE_SNAPSHOT_MODE=on` (documented in `📸️snapshot/🟦️.ts` `snapshotDueV1`, `cargo` is a `root`-mode command) the front door captured snapshot `sha256:40f48ea99beb` (44178 files, 14.4 s) and then the command inside the snapshot failed immediately: `Internal error: unknown command "cargo"; usage: repo ./📜️script.ts <repo|build|test> [args…] (reference a0e91c04)`. Three rounds of five attempts each (`🗑️generated/snapshot-mode-failure/` (g28-a2f-r1..r3, attempts 2-5 and rounds 2-3 moved there; r1-a1 was overwritten by the live rerun)) failed the same way, so (a2) never compiled under snapshot mode. Decision per the coordinator's rule: stop my driver by PID (26564, 20777, 23662) and rerun (a2) and later steps WITHOUT snapshot mode (live tree); the snapshot id is not available for those steps.

## Step (a2) targeted laws, editor-tests + editor-tests-2 (2026-11-29 12:43)

| crate | passed | failed | verdict | log |
| --- | --- | --- | --- | --- |
| editor-tests + editor-tests-2 | 7 | 5 | FAILED | `🗑️generated/g28-a2f-r1-a1.txt` |
- `editor-tests + editor-tests-2` envelope fault: `[TRACE] Drawing live envelope load faulted: None`

Unit cache: no `unit:*` lines in the log
Summary: `[repo cargo] units: 922 in total, 12 local hits, 59 fetched from the fleet (0 served from the lane seed), 851 compiled here, 0 offloaded to other machines, 0 build scripts served`
Host store refused: 0

Source snapshot mode OFF (live tree; mode on fails with unknown command cargo), step finished 2026-11-29 12:43:
- `Capturing a consistent source snapshot for repo cargo ...`
- `Source snapshot sha256:7c57ffa2d424: 44178 files (0 copied, 0 removed, 1 rounds, 0.45 s). This run reads only the snapshot; edits by others from now on do not touch it.`
- `[script] {"owner":"repository:build","command":"cargo:build-entry","stage":"running","activity":{"resource":"cargo:source-admission:{\"version\":1,\"phase\":\"cfg\",\"unit\":110,\"units\":928,\"packageName\":\"semio-framework-io-sqlite-snapshot\",\"readOperations\":0,\"files\":541,\"bytes\":6812917}","mode":"shared","elapsedMs":0}}`
- `[script] {"owner":"repository:build","command":"cargo:build-entry","stage":"running","activity":{"resource":"cargo:source-admission:{\"version\":1,\"phase\":\"complete\",\"unit\":110,\"units\":928,\"packageName\":\"semio-framework-io-sqlite-snapshot\",\"readOperations\":0,\"files\":555,\"bytes\":7050608}","mode":"shared","elapsedMs":0}}`
- `[script] {"owner":"repository:build","command":"cargo:build-entry","stage":"running","activity":{"resource":"cargo:source-admission:{\"version\":1,\"phase\":\"cfg\",\"unit\":423,\"units\":928,\"packageName\":\"semio-framework-value-snapshot-projection\",\"readOperations\":229,\"files\":2254,\"bytes\":32504841}","mode":"shared","elapsedMs":0}}`
- `[script] {"owner":"repository:build","command":"cargo:build-entry","stage":"running","activity":{"resource":"cargo:source-admission:{\"version\":1,\"phase\":\"complete\",\"unit\":423,\"units\":928,\"packageName\":\"semio-framework-value-snapshot-projection\",\"readOperations\":229,\"files\":2264,\"bytes\":32687826}","mode":"shared","elapsedMs":0}}`

#### Per-law coverage: (a2) targeted laws (2026-11-29 12:43)

| filter | tests matched | verdict |
| --- | --- | --- |
| `layers_panel_lists_default_layer` | 1 | green |
| `catalogue_panel_lists_the_ten_draggable_layer_kinds_and_no_boolean_operation_rows` | 1 | green |
| `drawing_labels_translate_panels_in_german` | 1 | green |
| `export_document_downloads_png_dxf_and_dwg` | 0 | NOT RUN (0 tests matched) |
| `eight_concurrently_admitted` | 0 | NOT RUN (0 tests matched) |
| `original_export_read_returns_under_exact_physical_grants` | 0 | NOT RUN (0 tests matched) |
| `envelope_laws` | 0 | NOT RUN (0 tests matched) |

Verbatim diagnostics:
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048576, maximum_capacity_bytes: 16729312, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 16, retained_capacity_bytes: 0, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 0, retained_capacity_bytes: 272, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 8, retained_capacity_bytes: 0, released_bytes: 16 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 16, retained_capacity_bytes: 0, released_bytes: 272 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 0, retained_capacity_bytes: 1120, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 24, retained_capacity_bytes: 0, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 8, retained_capacity_bytes: 0, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 24, retained_capacity_bytes: 0, released_bytes: 32 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 16, retained_capacity_bytes: 0, released_bytes: 1120 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 0, retained_capacity_bytes: 1968, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 40, retained_capacity_bytes: 0, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 16, retained_capacity_bytes: 0, released_bytes: 1968 }`
- `[DEBUG] a2 outcome kind=other issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048574, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 258, retained_capacity_bytes: 0, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048574, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 1149, retained_capacity_bytes: 0, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 4098 }`
- `[DEBUG] a2 outcome kind=complete issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }`
- `test unit_tests_2::envelope_laws::drawing_envelope_accepts_edits_without_assets ... [DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048576, maximum_capacity_bytes: 16729312, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 46, retained_capacity_bytes: 22, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 16, retained_capacity_bytes: 40, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 1024 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 24880 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 0, retained_capacity_bytes: 2048, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 208, retained_capacity_bytes: 0, released_bytes: 849 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 24, retained_capacity_bytes: 0, released_bytes: 13312 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 1416, retained_capacity_bytes: 1024, released_bytes: 0 }`
- `[DEBUG] a2 outcome kind=none issued=RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1048575, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 113 }`

Pump lines per law (first 8 and last, verbatim):
- `original_export_read_returns_under_exact_physical_grants`: 0 pump lines
- `drawing_envelope_accepts_edits_without_assets`: 0 pump lines
- `drawing_live_envelope_submit_recursive`: 0 pump lines
- `drawing_live_initializer_candidate_container`: 0 pump lines

#### Per-law coverage: (a2) targeted laws, CORRECTED parser (earlier table above missed tests that print under --nocapture) (2026-11-29 12:44)

| filter | tests matched | verdict |
| --- | --- | --- |
| `layers_panel_lists_default_layer` | 1 | green |
| `catalogue_panel_lists_the_ten_draggable_layer_kinds_and_no_boolean_operation_rows` | 1 | green |
| `catalogue_panel_lists_boolean_operations` | 0 | NOT RUN (0 tests matched) |
| `drawing_labels_translate_panels_in_german` | 1 | green |
| `export_document_downloads_png_dxf_and_dwg` | 1 | green |
| `eight_concurrently_admitted` | 1 | FAILED: unit_tests::window_laws::eight_concurrently_admitted_nudges_all_settle_and_move_eight_steps |
| `original_export_read_returns_under_exact_physical_grants` | 1 | FAILED: export_work_tests::original_export_read_returns_under_exact_physical_grants |
| `envelope_laws` | 6 | FAILED: unit_tests_2::envelope_laws::drawing_envelope_accepts_edits_without_assets, unit_tests_2::envelope_laws::drawing_live_envelope_submit_recursive_clone_swap_displaced_store_and_exact_ack_succeed, unit_tests_2::envelope_laws::drawing_live_initializer_candidate_container_commit_ack_cancel_stale_preserve |

### Step (a2) analysis (written 2026-11-29 12:44)

Built live (no snapshot mode), `g28-a2f-r1-a1.txt`, 922 units, 12 local hits, 59 fetched from the fleet, 851 compiled here (first cache hits seen); `write`, `editor-tests` and `editor-tests-2` were compiled in this run, after the test sources with `returned-pump` were last edited (08:32). The first coverage table above is wrong for laws that print under `--nocapture` (their `ok` is on a later line); the CORRECTED table is the valid one.
- Green: both panel laws (`layers_panel_lists_default_layer`, `catalogue_panel_lists_the_ten_draggable_layer_kinds_and_no_boolean_operation_rows`), `drawing_labels_translate_panels_in_german`, `export_document_downloads_png_dxf_and_dwg_with_their_own_media_types`. The old catalogue name matches 0 tests (NOT RUN, as expected).
- `eight_concurrently_admitted_nudges_all_settle_and_move_eight_steps` FAILED (red by decision) at `window-laws/🦀️.rs:151:5`: `assertion `left == right` failed: all eight nudges are admitted and registered before any settles` left 0, right 8.
- `original_export_read_returns_under_exact_physical_grants` FAILED at `export/tests/unit/🦀️.rs:171:5`: `assertion failed: terminal_is_empty(&work)` (the earlier `returned.is_none() && ...` assertion is no longer the first to fail). No `[returned-pump` line is printed because both prints (line 62 inside the returned-read pump closure, line 181 after the failing assertion) are never reached; the failure comes first.
- Envelope laws: three FAILED, each `left: Fault right: Ready` with refusal `None` (`envelope-laws/🦀️.rs:70`, `:82`, `:129`). `A2_OUT=1` outcome kinds in the log: 5x `kind=fault`, 1x `kind=complete`, 6x `kind=other`, 1613x `kind=none`. The worker hits `JobOutcomeView::Fault`, not Complete-without-ticket: the `Fault{..}` arm at `📨️envelope-decode-and-ingress/🦀️.rs:261` is the branch that loses the cause; `envelope-decode-fault-cause.patch` targets exactly that arm. (5 fault outcomes = the 3 failing laws plus the 2 laws that expect a rejection.) The reason the worker itself faults on an edit-bearing envelope is still unknown.

## Step (a4) panels: editor-interaction-tests (layers/properties panel laws) (2026-11-29 12:55)

| crate | passed | failed | verdict | log |
| --- | --- | --- | --- | --- |
| semio-s-artifact-draw-drawing-editor-interaction-tests | 41 | 3 | FAILED | `🗑️generated/g28-a4i-r1-a1.txt` |
- `semio-s-artifact-draw-drawing-editor-interaction-tests` `panels::layers::tests::host_windows_materialise_exactly_their_slice`: `thread 'panels::layers::tests::host_windows_materialise_exactly_their_slice' (20082551) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️interaction/🧪️tests/🥣️companion/././../../../📌️panels/🗂️layers/🧪️tests/🔬️unit/🦀️.rs:83:9:
row 100 is inside the window: {"accessibility":{},"bindings":[{"action":{"name":"interactionSelect","scope":"drawing-play","version":1},"args":{"domainId":"strokes"},"trigger":"activate"},{"action":{"name":"dropOnLayerTree","scope":"drawing-play","version":1},"trigger":"drop"}],"children":[{"accessibility":{},"bindings":[],"children":[{"accessibility":{"label":"Sha`
- `semio-s-artifact-draw-drawing-editor-interaction-tests` `panels::layers::tests::every_layer_kind_stays_reachable_from_the_catalogue`: `thread 'panels::layers::tests::every_layer_kind_stays_reachable_from_the_catalogue' (20082549) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️interaction/🧪️tests/🥣️companion/././../../../📌️panels/🗂️layers/🧪️tests/🔬️unit/🦀️.rs:181:13:
drawing-play-catalogue.bool is a command, not a catalogue entry: {"accessibility":{},"bindings":[],"children":[{"accessibility":{},"bindings":[],"children":[{"accessibility":{"label":"Path"},"bindings":[],"children":[],"component":{"dragData":{"application/x-semio-drawing-layer-kind":"{\"kind\":\"path\"}"},"draggable":true,"icon":"pen-tool","label":"Path",`
- `semio-s-artifact-draw-drawing-editor-interaction-tests` `panels::layers::tests::layer_rows_are_reorder_sources_under_one_move_layer_drop_binding`: `thread 'panels::layers::tests::layer_rows_are_reorder_sources_under_one_move_layer_drop_binding' (20082552) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️interaction/🧪️tests/🥣️companion/././../../../📌️panels/🗂️layers/🧪️tests/🔬️unit/🦀️.rs:118:5:
the drop binding dispatches moveLayer: {"accessibility":{},"bindings":[{"action":{"name":"interactionSelect","scope":"drawing-play","version":1},"args":{"domainId":"strokes"},"trigger":"activate"},{"action":{"name":"dropOnLayerTree","scope":"drawing-play","version":1},"trigger":"drop"}],"children":[{"accessibility":{},"bindings":[],"children":[`

Unit cache: no `unit:*` lines in the log
Summary: `[repo cargo] units: 908 in total, 384 local hits, 247 fetched from the fleet (0 served from the lane seed), 277 compiled here, 0 offloaded to other machines, 0 build scripts served`
Host store refused: 0

Source snapshot mode OFF (live tree; mode on fails with unknown command cargo), step finished 2026-11-29 12:55:
- `Capturing a consistent source snapshot for repo cargo ...`
- `Source snapshot sha256:0739e87fd135: 44187 files (0 copied, 0 removed, 2 rounds, 0.69 s). This run reads only the snapshot; edits by others from now on do not touch it.`
- `[script] {"owner":"repository:build","command":"cargo:build-entry","stage":"running","activity":{"resource":"cargo:source-admission:{\"version\":1,\"phase\":\"cfg\",\"unit\":109,\"units\":829,\"packageName\":\"semio-framework-io-sqlite-snapshot\",\"readOperations\":0,\"files\":532,\"bytes\":6738155}","mode":"shared","elapsedMs":0}}`
- `[script] {"owner":"repository:build","command":"cargo:build-entry","stage":"running","activity":{"resource":"cargo:source-admission:{\"version\":1,\"phase\":\"complete\",\"unit\":109,\"units\":829,\"packageName\":\"semio-framework-io-sqlite-snapshot\",\"readOperations\":0,\"files\":546,\"bytes\":6975846}","mode":"shared","elapsedMs":0}}`
- `[script] {"owner":"repository:build","command":"cargo:build-entry","stage":"running","activity":{"resource":"cargo:source-admission:{\"version\":1,\"phase\":\"cfg\",\"unit\":421,\"units\":829,\"packageName\":\"semio-framework-value-snapshot-projection\",\"readOperations\":46,\"files\":2235,\"bytes\":31114338}","mode":"shared","elapsedMs":0}}`
- `[script] {"owner":"repository:build","command":"cargo:build-entry","stage":"running","activity":{"resource":"cargo:source-admission:{\"version\":1,\"phase\":\"complete\",\"unit\":421,\"units\":829,\"packageName\":\"semio-framework-value-snapshot-projection\",\"readOperations\":46,\"files\":2245,\"bytes\":31297323}","mode":"shared","elapsedMs":0}}`

Per law:
- `clipboard::tests::drawing_clipboard_dependency_admission_replays_independent_graph_fixtures`: ok
- `clipboard::tests::drawing_clipboard_asset_entry_admission_preserves_original_samples_and_backing`: ok
- `clipboard::tests::drawing_clipboard_assets_and_cut_inverse_are_atomic`: ok
- `clipboard::tests::drawing_clipboard_neutral_records_hydrate_to_their_serde_packets`: ok
- `example::primary_asset_is_nonempty`: ok
- `clipboard::tests::drawing_clipboard_boolean_operand_displacement_survives_parent_change`: ok
- `clipboard::tests::drawing_clipboard_world_placement_matches_neutral_fixtures`: ok
- `clipboard::tests::drawing_clipboard_dependency_fixture_and_repeated_identity_are_complete`: ok
- `clipboard::tests::drawing_clipboard_hydration_preserves_admitted_identity_and_depth_refusal_owners`: ok
- `panels::layers::tests::artifact_panel_holds_only_layers_and_the_empty_hint`: ok
- `clipboard::tests::drawing_clipboard_native_codec_matches_serde_and_resumes_large_text`: ok
- `panels::layers::tests::closed_containers_stamp_totals_and_materialise_no_children`: ok
- `panels::layers::tests::host_windows_materialise_exactly_their_slice`: FAILED
- `panels::layers::tests::domain_bound_rows_carry_granularity_and_one_tree_binding`: ok
- `panels::layers::tests::every_row_key_is_its_topology_identity`: ok
- `clipboard::tests::drawing_clipboard_maximum_body_roundtrips_shared_wire_envelope`: ok
- `panels::layers::tests::every_layer_kind_stays_reachable_from_the_catalogue`: FAILED
- `panels::layers::tests::layer_rows_are_reorder_sources_under_one_move_layer_drop_binding`: FAILED
- `panels::layers::tests::oversized_document_stamps_totals_and_never_a_continuation_row`: ok
- `panels::properties::tests::authored_geometry_controls_match_shared_inspector_contract`: ok
- `panels::properties::tests::blend_inspector_exposes_every_mode_and_preserves_mixed_and_locked_states`: ok
- `panels::properties::tests::fill_rule_inspector_preserves_choice_mixed_state_and_lock`: ok
- `panels::properties::tests::gradient_coordinates_and_stops_have_labeled_rows`: ok
- `panels::properties::tests::gradient_inspector_projects_type_coordinates_and_stops`: ok
- `panels::properties::tests::group_isolation_inspector_exposes_localized_common_mixed_and_locked_states`: ok
- `panels::properties::tests::inspector_actions_respect_selection_eligibility`: ok
- `panels::properties::tests::inspector_controls_bind_the_events_the_host_dispatches`: ok
- `points::tests::modified_point_picks_match_neutral_selection_contract`: ok
- `points::tests::point_marquee_matches_transformed_anchor_and_merge_fixtures`: ok
- `points::tests::point_reference_parser_rejects_ambiguous_addresses`: ok
- `points::tests::point_references_match_neutral_topology_and_blake3_oracle`: ok
- `presence::tests::setting_both_fields_inverts_to_the_negative_diff`: ok
- `presence::tests::setting_one_field_carries_only_that_field`: ok
- `tests::document_topology_matches_language_neutral_fixture`: ok
- `tests::point_topology_obeys_ancestor_restrictions_and_actual_handles`: ok
- `panels::properties::tests::inspector_exposes_localized_shape_conversion_only_for_editable_shapes`: ok
- `panels::properties::tests::inspector_path_nodes_publish_localized_edit_actions`: ok
- `panels::properties::tests::inspector_selection_fixtures`: ok
- `panels::properties::tests::inspector_stroke_controls_are_localized`: ok
- `panels::properties::tests::layer_stack_controls_are_localized_and_dispatch_semantic_operations`: ok
- `panels::properties::tests::node_coordinates_are_grouped_into_readable_pairs`: ok
- `panels::properties::tests::node_mode_and_simplification_controls_dispatch_semantic_edits`: ok
- `panels::properties::tests::text_inspector_is_multiline_localized_and_commits_on_blur`: ok
- `panels::properties::tests::ungroup_control_appears_for_editable_groups_in_both_languages`: ok

Failing assertions (verbatim):
- `panels::layers::tests::host_windows_materialise_exactly_their_slice`: `row 100 is inside the window: {"accessibility":{},"bindings":[{"action":{"name":"interactionSelect","scope":"drawing-play","version":1},"args":{"domainId":"strokes"},"trigger":"activate"},{"action":{"name":"dropOnLayerTree","scope":"drawing-play","version":1},"trigger":"drop"}],"children":[{"accessibility":{},"bindings":[],"children":[{"accessibility":{"label":"Shape 110"},"bindings":[],"children":[],"component":{"defaultOpen":false,"description":"normal","dimmed":false,"dragData":{"application/x-semio-tree-row-reorder":"{\"layerId\":\"shape-110\"}"},"draggable":true,"granularity":"stroke","icon":"square","label":"Shape 110","type":"treeItem"},"disabled":false,"key":"shape-110"},{"accessibility":{"label":"Shape 111"},"bindings":[],"children":[],"component":{"defaultOpen":false,"description":"normal","dimmed":false,"dragData":{"application/x-semio-tree-row-reorder":"{\"layerId\":\"shape-1`
- `panels::layers::tests::every_layer_kind_stays_reachable_from_the_catalogue`: `drawing-play-catalogue.bool is a command, not a catalogue entry: {"accessibility":{},"bindings":[],"children":[{"accessibility":{},"bindings":[],"children":[{"accessibility":{"label":"Path"},"bindings":[],"children":[],"component":{"dragData":{"application/x-semio-drawing-layer-kind":"{\"kind\":\"path\"}"},"draggable":true,"icon":"pen-tool","label":"Path","type":"treeItem"},"disabled":false,"key":"drawing-play-catalogue.path"},{"accessibility":{"label":"Rectangle"},"bindings":[],"children":[],"component":{"dragData":{"application/x-semio-drawing-layer-kind":"{\"kind\":\"shape:rect\"}"},"draggable":true,"icon":"square","label":"Rectangle","type":"treeItem"},"disabled":false,"key":"drawing-play-catalogue.shape:rect"},{"accessibility":{"label":"Ellipse"},"bindings":[],"children":[],"component":{"dragData":{"application/x-semio-drawing-layer-kind":"{\"kind\":\"shape:ellipse\"}"},"draggable":`
- `panels::layers::tests::layer_rows_are_reorder_sources_under_one_move_layer_drop_binding`: `the drop binding dispatches moveLayer: {"accessibility":{},"bindings":[{"action":{"name":"interactionSelect","scope":"drawing-play","version":1},"args":{"domainId":"strokes"},"trigger":"activate"},{"action":{"name":"dropOnLayerTree","scope":"drawing-play","version":1},"trigger":"drop"}],"children":[{"accessibility":{},"bindings":[],"children":[{"accessibility":{"label":"Group 0"},"bindings":[],"children":[{"accessibility":{"label":"Nested 0"},"bindings":[],"children":[],"component":{"defaultOpen":false,"description":"normal","dimmed":false,"dragData":{"application/x-semio-tree-row-reorder":"{\"layerId\":\"nested-0\"}"},"draggable":true,"granularity":"stroke","icon":"square","label":"Nested 0","type":"treeItem"},"disabled":false,"key":"nested-0"},{"accessibility":{"label":"Nested 1"},"bindings":[],"children":[],"component":{"defaultOpen":false,"description":"normal","dimmed":false,"dragDa`

## Step (a4w) window laws: NOT RUN (written 2026-11-29 13:16)

`editor-tests window_laws` did not run: the build failed compiling `semio-s-artifact-stdio-contract` (`E0432`, `..._editing_artifact_tree_view`), a mid-edit race while someone carves that module into its own crate (files edited 13:08-13:15). Not Draw. Log: `g28-a4w-r1-a1.txt`. Driver stopped by PID (24937, 89269, 89276) between steps for the patch batch.

## Patch batch applied (written 2026-11-29 13:17)

Driver held between steps (own PIDs 24937, 89269, 89276). Dry run first with `patch -p1 -N --dry-run` (exit 0, no reject, fuzz or offset for all three), then applied with `patch -p1 -N` in this order, all exit 0: `envelope-decode-fault-cause.patch` (2 files), `remove-zero-diagnostics.patch` (9 framework files), `delete-selection-split.patch` (4 files: Draw manifest, delete-selection tests, utility laws, the journey keyboard script). No `.rej` or `.orig` left. No git command touched the tree. Next: check round (Draw crates, then `semio-framework-job` in `🧰️framework`) for fallout of these patches only.

## Check round 6 (2026-11-29 14:09)

Log: `🗑️generated/g28-chk6-r1-a*.txt`

Result: clean.

Unit cache: no `unit:*` lines in the log
Summary: `[repo cargo] units: 1026 in total, 138 local hits, 26 fetched from the fleet (0 served from the lane seed), 862 compiled here, 0 offloaded to other machines, 14 build scripts served`
Host store refused: 0
