# 🧊️ wfc3d production notes

Artifact folder: `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d`.

## Verification

Command prefix: `SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never repo cargo --store=shared --configuration=prototype --`, manifest: the artifact's `Cargo.toml`.

| Run | Result |
| --- | --- |
| `check --tests --workspace` | Failed: `semio-s-artifact-wfc-3d-config`, two fields missing in `replace-config`. Fixed. |
| `check --tests --workspace --keep-going` | Failed, only in `semio-s-artifact-wfc-3d-wfc3d` (editor): 8 errors in the lib, 9 in the lib test (missing `Buildable` import, viewer call signature, private `writable`). Fixed afterwards. |
| `test --no-fail-fast --workspace` | No wfc3d test has run yet. One run stopped on a stale lock file (updated offline; one internal edge, no external version moved). The next stopped in the framework: `semio-plugin-window-transient`, E0425, `borrowed_canvas_surface` is called in `🗺️canvas-manifest/🦀️.rs` and defined nowhere. Reported to the coordinator. |

So the non-test crates have **not** all passed a check yet: the editor crate failed, and the two crates that depend on it (`📦️packages/🦀️rust` and the schema unit tests) were therefore never checked. Reading their sources and test mounts by hand (changed literals, helper signatures, visibility of the items the tests use) found no further error; that is no substitute for the compiler, and borrow errors in the editor crate could still surface once its type errors are gone.

TypeScript:

| Run | Result |
| --- | --- |
| `bun test` over all `🧪️tests` `🟦️.ts` files | 50 pass, 0 fail, 10 files. |
| `repo typecheck --local <artifact>` | 4 errors in the marks oracle and the SQLite snapshot reader. Fixed; not rerun yet. |

## Checkpoint refusal (engine `SWFCJ005`)

`Wfc3dInferenceJob` states its scope (`with_scope(None)`, a full solve). A refused checkpoint starts a fresh solve, `restore_refusal()` returns the typed reason and every later preview carries its stable code after the 25 header bytes. The test is `a_checkpoint_of_another_selection_is_refused_and_the_solve_starts_fresh` (pins and restrictions; a full solve has no scope to differ). No wfc3d fixture holds checkpoint bytes.

Open: no wfc3d UI restores a checkpoint (only a caller of the inference job passes one), so no English/German message is shown to a user anywhere yet.

## Run in the graph window (finding 1 of `browser-acceptance.md`)

`graph::render` now takes a `GraphRun` (built by `graph_run` from the live tick, else from the committed solve): each node says in words whether its slot is open with a candidate count, collapsed, pinned, contradicting, just decided or undone; `status_json` marks the decided slot, the wave and the contradiction; a line above the canvas names the phase (no run, solving, paused, finished, contradiction) and the progress. Tests: `the_scene_changes_between_the_steps_of_a_run`, `the_graph_body_follows_the_ticks_of_a_run`. Not yet compiled or run, and not seen in a browser; the graph body is now a column of that line and the surface.

German wording: pinned is "Angeheftet", pin is "Anheften"; "Festgelegt" only for solver decisions.

## Keyboard and gestures

Chords (`✏️editor/⌨️keyboard/🧫️fixtures/⌨️chords.json`): wfc2d's `shift+enter` collapse selected, `shift+p` pin, `shift+u` release, `shift+k` keep, `shift+n` neighbours, `shift+c` connected; select all (`mod+a`) and the run controls (`mod+enter`, `mod+alt+enter`, `mod+alt+arrowright`, `mod+.`, `mod+shift+enter`) are the framework's. TypeScript chord test: 3 pass. Rust `the_editor_is_operable_by_keyboard_alone`: not yet run. Pin by key uses the armed tile.

3D rectangle selection (World3dHost, `world3dLeftPressOrbits`): a plain left drag orbits. Shift+drag draws a rectangle that adds, Ctrl/Cmd+drag one that subtracts, Shift+Ctrl/Cmd+drag one that inverts. The preview window now declares the host's `select` (rectangle) and `selectLasso` (polygon) utilities; with one armed, a plain left drag selects. None is armed at start. Rust test `the_preview_declares_the_selection_utilities`: not yet run.

The status line counts solver-decided and pinned slots separately ("Festgelegt: n · Angeheftet: n").

## Shared test causes (stand-in, 2026-12-22, 22:11)

Applied before the queued test run (pid 85899) got its grant. The check that ended 22:07 with exit 0 does not cover these edits; nobody has compiled them yet.

| Cause | Verdict |
| --- | --- |
| 1 window id in the start effect | Applied, fixed. `start_fill_effects` named no window. It now takes one; `Wfc3dCommandScope` reads it from the view (retained and direct route); Solve and collapse refuse without one (`wfc3d.window.required`, en/de). |
| 2 tick counting | Does not apply: `one_tick_carries_at_most_one_choice` reads the counter from the tick itself. |
| 3 verbs and declarations | Every mutation kind has a verb (`set-slot-positions` is the inverse of `drag-slots`, no verb of its own). `change-solver` had no `action_describe`; added. |
| 4 failure reasons in the host inference | Does not apply: the parent job lends the child's fault unchanged, and `the_solver_settings_reach_the_engine_job` already expects all three codes. |
| 6 option labels | Applied: the `fixed`/`luby` condition of `change-solver` had none. |
| 7 inference tests | Does not apply by reading: the odd cycle has six free slots (more than one decision level) and the checkpoint test reuses one `Operation`. The pending run proves it or not. |

Changed files (below `🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any`):

- `✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs` (cause 1)
- `✏️editor/🧺️batch-commands/🦀️.rs`, `✏️editor/🔗️graph-view-and-editor/🦀️.rs`, `✏️editor/🧵️retained-commands/🦀️.rs` (cause 1)
- `✏️editor/🦀️.rs` (cause 3), `🧬️schema/🧬️mutations/⚙️change-solver/🧬️schema/🔣️.json` (cause 6)
- `✏️editor/🧺️batch-commands/🧪️tests/🔬️unit/🦀️.rs`: new test `a_solve_names_the_dispatching_window`. Reason: the law that was missing.
- The wfc3d part of `close-and-history-arena-guards.patch` (7 rendering test files under `✏️editor` and `👁️viewer`, dry run clean). Reason: a test that renders without holding the shared UI arena makes `closes_mid_reserved_commit` fail by timing.

No existing assertion was changed.

## Large documents: prepared, not applied

Patch `wfc3d-large-documents.patch` (this folder; `patch -p1` from the repository root, dry run clean at 22:20), generated by `wfc3d-large-documents-build.py`. It needs the engine API `drain_changed`.

Contents: fill ticks fed by `drain_changed` (no rescan after a backtrack, no periodic keyframe, `keep-preview` record updated per changed slot); a run that exhausts its backtracks or attempts keeps the decided slots and commits them as the preview; one table of every engine stop code with en/de text, used by the run reasons and the fault notices (`wfc3d.solve.*`); headless budget from slots times tiles; output limit 8 MiB with refusal at admission; fixture, TypeScript oracle and Rust laws. The oracle passed in a mirror of the patched files (3 pass, pinned bun directly, not `repo`). No Rust of the patch is compiled.

Still open after the patch:

- A keyframe (start of a resumed view, end of a run) lists every decided slot and must fit `TOOL_RUN_TICK_BYTES_MAX` (262,144 bytes, a few thousand slots). Larger documents are refused with a named code, not solved. Chunked keyframes are needed.
- The 3D view sends only changed records in its instance lane, but `render_picked` still builds all records and `Wfc3dFillFolds::resolve` clones the whole fold on every render.
- Not verified: that the framework delivers the commit effect of a run that ends `Faulted`, and where a user sees the raw code of a headless inference job (notice codes must have three dot segments, engine codes do not).
- In a scoped run a slot outside the scope that propagation narrows to one tile is still listed as decided, as before.
- The keyframe interval stays as a ledger parameter (set to `u32::MAX`), because the delta vector shared with wfc2d drives it.

## Further additions (stand-in, 22:28-22:30, before the test run started)

- The wfc3d part of `close-mid-run-editor-tests.patch` is applied (fill unit test `closing_mid_run_releases_the_job_and_dispatches_nothing`). Not compiled.
- Run records are released with the instance: `problem::release_instance` / `holds_instance`; `Wfc3dEditor` reports `mounted_jobs_terminal_is_empty` false while an instance holds a record, so the close ladder calls `mounted_job_close_step`, which releases it. Test `a_closing_instance_releases_its_run_records` covers the records and the hook's predicate, not a real instance close. Assumed, not verified: the runtime instance id equals `operation.app_instance_id`, and a close step with zero demand is accepted.
- The large-documents patch was regenerated on this state (dry run clean).

## Mutate feature case

`🧪️tests/🧩️mutate-wfc3d-1` failed its contract (seen by `repo test-file`): no `change-solver` row although its vectors exist, and two rows named `drag-slots`. Fixed: the Examples tables have `id | kind | vector`; `change-solver` retunes is a row; the second drag vector is named by its registered scenario id `skips-a-slot-the-corridor-lacks`; the Python and Rust adapters read the kind from the doc string instead of the row id. Reason: the row id must be unique, the kind need not be. After the change the contract phase reported no breach. The wfc2d, grid2d and other sibling features may have the same duplicate ids.

Still to run (later, after the workspace tests; it builds a Rust host): `repo test-file --level=long` on `🧪️tests/🧩️mutate-wfc3d-1/🥒️.feature`. Neither the Rust nor the Python adapter has executed a scenario since the change. Checked without Rust: the Python model reproduces and inverts the `change-solver/retunes` and `drag-slots/skips` vectors.

## Oracles run

`repo test-file` on the 12 wfc3d TypeScript/Python files and the feature: 11 passed, the feature failed as above.

Also not run by me: `🧪️tests/🎚️mutate-wfc-wfc3d-1-any-editor-config/🥒️.feature` and `🧪️tests/🫧️mutate-wfc-wfc3d-1-any-editor-transient/🥒️.feature` (they need the Rust host too).

## Large documents, second round (patch since applied, see the section below on it; not compiled)

Files: `wfc3d-large-documents.patch`, built by `wfc3d-large-documents-build.py` with `wfc3d-large-documents-parts.py`. `patch -p1 --dry-run` is clean on the current tree. TypeScript oracles run in a throwaway mirror with the pinned bun: large-documents 3 pass, parts 2 pass. No Rust was built. This replaces the open points of the first round.

1. **Parts.** Format in `production-contract.md`. Ticks and the finished result split at 65,536 bytes; fold, commit route and shown record join them.
2. **Finished result.** The live code has the reported bug in a stronger form: `finish_success` sends the whole solve in one `commit-fill`, and when the final tick exceeds 262,144 bytes it publishes a capacity fault and dispatches nothing, so the result is lost, not truncated. The patch sends it in parts and emits one `SetSolve` when the last arrived.
3. **Failed run.** The commit effect itself would be delivered: `drive_tool_run_turn` drains the port's effects before it drives the job, whatever the run state. But the `Fault` publication that followed is refused by the driver (`"original fault requires its retained diagnostic receiving owner"`), so the run never reads as Faulted, and `fault_tool_run` would discard the preview. The patch settles budget and attempt exhaustion as `Complete` with a danger step. `finish_fault` (internal errors) still goes through the refused path: framework gap, not fixed.
4. **SCOPES and SHOWN.** Both assumptions hold. The host binds the instance id (`⚛️reactor/🏃️runtime/📦️instances/🚪️opening/🦀️.rs:154`) under which it routes commands (`meta.instance_id` becomes `app_instance_id`), and the tool run identity uses the bound id. A zero close demand is funded by any grant with one item (`plugin_grant_funds`), `original_lifecycle_step` accepts `Complete` with zero progress when the terminal witness is true, and `advance_close_batch` stops on it. No tree change.
5. **3D view.** An incremental path exists: `World3dScene.instances_delta_json`. It is not enough to send only changed cells, see below. The patch adds a record cache per pane, so a slot or edge record is built and serialised again only when what it shows changed; the JSON array is still concatenated on each render.

### What the framework lacks for a view update of only the changed cells

- `instances_json` is authoritative on every publication. Lanes are skipped only when their text is unchanged, so one changed cell republishes the whole instance lane.
- The TypeScript host (`advanceWorldInstanceResidency`) applies a delta by id only when nothing is removed or added and the count matches, and otherwise parses the full list.
- The wgpu renderer ignores the delta lane.

Needed: a scene contract rule that the instance lane may be left out while a delta chains onto the held revision, residency with insert and remove in both renderers, a way to ask for the full list after a gap, and shared fixtures (`World3dScene` in Rust, the lane tables in Rust and TypeScript, both hosts). Not changed.

Still built over the whole document on each render: `PreviewMarks::from_transient` (one propagation over all slots when no run is live), the live fold's `as_payload`, the neighbourhood and annotation scan.

### Still open after the patch

- **Document size gate.** The retained commands refuse every edit when slots + edges + tiles + rules exceed 4,096 (`wfc3d_retained_extent`). The patch exempts `solve` and `commit-fill`. `keep-preview` and all edits stay refused, so a large result can be shown but not pinned. Lifting this needs multi-step retained commands. The same constant exists in wfc2d and bitmap.
- **Result size.** A stored result is limited to 8 MiB (`MAX_WFC3D_OUTPUT_BYTES`, refused with `wfc3d.solve.document-too-large`), because one `SetSolve` must fit the framework's 32 MiB output cap. At 65,536 slots that allows about 120 bytes of slot id plus tile id per slot. Lifting it needs the transient to store indices instead of ids, or a transient mutation that appends.
- **Parts held in process memory** in the commit route (`problem::join_commit`), not in event-sourced state.
- **Unverified without a build or a host:** that the declared 32 MiB output bytes is admitted for a bounded first step, and that several `commit-fill` actions of one port are executed in order.
- **Changed tests:** `fill_completion_envelopes_follow_the_actual_tick_carrier` (an oversized result is now stored in parts instead of publishing nothing, and the output bytes come from the new fixture key `wfc3dOutputMaximumBytes`; wfc2d keeps `outputMaximumBytes`); the preview unit test passes record references to `delta_lane` (new signature); one editor unit test literal names `part` and `parts` (new members).

## The same result bug in the other editors (read only)

- **wfc2d:** present. `✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs`, `finish_success` (near line 1050) and `commit_fill_effect` (near 729): whole payload in one message, and nothing dispatched when the final tick exceeds 262,144 bytes. Its retained route also gates at 4,096 items.
- **grid2d:** present. `🪣fill/🦀️.rs`, `commit_effect` (near line 194), called from `finish_success` (near 665): the whole commit goes into one `solveJson`, while `GRID2D_RETAINED_RAW_BYTES` is 1 MiB (`✏️editor/🦀️.rs:324`) and the schema allows 262,144 cells.
- **bitmap:** not found. `🌡️fill/🦀️.rs`, `commit_solve` (near line 650) sends one message, but `BITMAP_RETAINED_RAW_BYTES` is derived from the maximum output of 512 x 512 cells.
- **grid3d:** its session's script splits by cell windows (`first`, `count`) and appends in the transient. To share the format it should number the windows with `part` and `parts` and apply only the complete list.

## wfc2d mutate feature

`wfc2d-mutate-rows.patch` (for the wfc2d session, not applied): unique row ids for the two `drag-slots` vectors, a `kind` column, the missing `change-solver` rows, and both adapters reading the kind from the doc string. Dry run clean; the two affected vectors reproduce, diff and invert with its Python reference. The `--level=long` feature itself was not run.

## Large documents patch applied (stand-in, 2026-12-22)

`wfc3d-large-documents.patch` is in the tree (18 files, dry run clean, no rejects; applied while test run pid 85899 was still waiting for memory). The earlier "not applied" headings above are history. After applying: `repo test-file` on the 13 wfc3d TypeScript oracle files passed, and the Python reference replayed 28 vectors with 0 problems. No Rust of this patch is compiled.

## Keep solution: second patch, prepared, not applied

Patch `wfc3d-keep-solution.patch`, built by `wfc3d-keep-solution-build.py` (run in a directory with `a/` = tree and `b/` = copy). `patch -p1 --dry-run` is clean from the repository root. It applies on top of the first patch.

### What it changes

- **One mutation, one undo step.** New document mutation `set-slot-pins {layout, pins}` (binary tag 22, `sync_bounded`). `pins` is base64 of one little-endian u16 per slot in document order: a tile index, `0xFFFE` to unpin, `0xFFFF` to leave. `layout` is SHA-256 over the length-prefixed slot ids, four `0xFF` bytes and the tile ids; another slot or tile list is refused with `mutation.target-missing`. It is its own inverse. 65,536 slots are 174,764 characters (limit of one operation: 258,048) and 2 edit rows (limit 65,536).
- **`keep-preview`** emits that one mutation and is exempt from the 4,096 item gate.
- **Stored result.** `Wfc3dTransient` and `SetSolve` are `{cells, contradiction, sourceRevision}` with the same packing (`0xFFFF` = open). `commit-fill` is the `SetSolve` itself in one message, so the result needs no parts and no 8 MiB cap; parts remain for ticks only. The declared output bytes go back to the value at HEAD.
- **Stale result.** Keeping after the document changed faults `wfc3d.preview.stale`: "The document changed after this solve. Solve again, then keep the result." / "Das Dokument wurde nach dieser Lösung geändert. Erneut lösen und das Ergebnis dann übernehmen."

### Where the limits came from

- The 4,096 limit is the editor's constant `WFC_3D_RETAINED_WORK_ITEMS` with `wfc3d_retained_extent`. The framework only compares the declared extent with that declared maximum.
- The stored result was limited by transient publication admitting `encode_op` up to 1 MiB (about 8,700 slots), not by 8 MiB as written above.

### The other editors (read only)

| Editor | Extent gate at 4,096 | Keeping a solution | Limit |
|---|---|---|---|
| wfc2d | none | one pin mutation per slot | refused above 32,768 changed pins (65,536 rows per edit) |
| grid2d | none | one `assign` mutation | none found (schema: 128 x 128) |
| bitmap | keep is exempt | one or two mutations | none found |
| grid3d | yes (`grid3d_retained_extent`, keep not exempt) | one pin mutation per cell | refused above 4,096 items, and above 32,768 cells by rows |

### Limits that remain

- Every other wfc3d edit is still refused above 4,096 items.
- The mutation has no history target, so two concurrent keeps are ordered, and the later one wins per slot it names.
- Not measured: the step budget of packing, diffing (65,536 patches) and applying in one retained step; whether any store path bounds the size of the in-memory diff.
- The `🚪️io` text and binary hunks of the new mutation are in the patch only so that it compiles. The op-form round trip and SQLite files belong to another agent, who has to check them.

### Tests and oracles

- Language-agnostic: `🧷️set-slot-pins/🧪️tests/🧫️fixtures/📏️packed-slots.json`; three mutation quintets (applied, release and keep, refused layout); batch vector; feature rows.
- Oracles run in a mirror with the pinned bun and Python: 14 TypeScript files, 62 pass, 0 fail (node `Buffer` and SHA-256 for packing and digest); the Python second implementation replays 31 vectors, 0 problems.
- Not run: every Rust test of this patch, and both feature hosts.

### Changed existing tests, with reasons

- Mutation unit: 22 to 23 kinds, two fixture rows, three committed vectors: there is a new kind. `committed_restriction_vectors_hold` is now `committed_vectors_hold`.
- Editor unit: `set-slot-pins` joins the kinds without a command of their own (only `keep-preview` emits it); keep asserts one mutation, no second record when nothing moves, and the stale fault.
- Batch vector and TypeScript model: the full keep case expects 1 mutation instead of 2.
- Transient, viewer, preview and retained completion tests: build packed cells instead of assignment rows.
- Fill unit: the envelope test proves the largest stored result fits one command, reads `outputMaximumBytes` again (the key `wfc3dOutputMaximumBytes` is removed from the shared fixture); "committed in parts" is now "stored by the next step".

### Files

Paths below `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/`, the last ones below `✏️s/🔌️plugins/🀄️wfc/`.

- `✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs`
- `✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🧪️tests/🔬️unit/🦀️.rs`
- `✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🧮️problem/🦀️.rs`
- `✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🦀️.rs`
- `✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🧪️tests/🔬️unit/🦀️.rs`
- `✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🧱️scene/🦀️.rs`
- `✏️editor/🔗️graph-view-and-editor/🦀️.rs`
- `✏️editor/🧪️tests/🔬️unit/🦀️.rs`
- `✏️editor/🧵️retained-commands/🦀️.rs`
- `✏️editor/🧺️batch-commands/🦀️.rs`
- `✏️editor/🧺️batch-commands/🧪️tests/🧩️batch/🟦️.ts`
- `✏️editor/🧺️batch-commands/🧪️tests/🧫️fixtures/🧺️batch.json`
- `✏️editor/🫧️transient/🦀️.rs`
- `✏️editor/🫧️transient/🧪️testing/🦀️.rs`
- `✏️editor/🫧️transient/🧪️tests/🔬️unit/🦀️.rs`
- `✏️editor/🫧️transient/🧬️schema/🧬️mutations/🏁️set-solve/🦀️.rs`
- `✏️editor/🫧️transient/🧬️schema/🧬️mutations/🦀️.rs`
- `👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️preview/🦀️.rs`
- `👁️viewer/🧪️tests/🔬️unit/🦀️.rs`
- `🔮️oracles/🔣️.json`
- `🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio`
- `🚪️io/💾️binary/🧬️mutations/🛬️original/🦀️.rs`
- `🚪️io/📝️text/🧬️mutations/🅰️.g4`
- `🚪️io/📝️text/🧬️mutations/📖️.grammar.semio`
- `🚪️io/📝️text/🧬️mutations/🔤️.ebnf`
- `🚪️io/📝️text/🧬️mutations/🦀️.rs`
- `🧪️tests/🧩️mutate-wfc3d-1/🐍️.py`
- `🧪️tests/🧩️mutate-wfc3d-1/🥒️.feature`
- `🧪️tests/🧫️fixtures/🧩️mount-contract/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/⛔️refuses-a-changed-layout/🎯️outcome/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/⛔️refuses-a-changed-layout/📸️snapshot/➡️after/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/⛔️refuses-a-changed-layout/📸️snapshot/⬅️before/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/⛔️refuses-a-changed-layout/🔺️diff/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/⛔️refuses-a-changed-layout/🦠️mutation/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/🔀️releases-a-pin-and-keeps-the-rest/🎯️outcome/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/🔀️releases-a-pin-and-keeps-the-rest/📸️snapshot/➡️after/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/🔀️releases-a-pin-and-keeps-the-rest/📸️snapshot/⬅️before/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/🔀️releases-a-pin-and-keeps-the-rest/🔺️diff/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/🔀️releases-a-pin-and-keeps-the-rest/🦠️mutation/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/🧷️pins-the-whole-solution/🎯️outcome/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/🧷️pins-the-whole-solution/📸️snapshot/➡️after/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/🧷️pins-the-whole-solution/📸️snapshot/⬅️before/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/🧷️pins-the-whole-solution/🔺️diff/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧷️set-slot-pins/🧷️pins-the-whole-solution/🦠️mutation/🔣️.json`
- `🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml`
- `🧬️schema/📸️snapshot/🦀️.rs`
- `🧬️schema/🧬️mutations/🎯️history-target/🦀️.rs`
- `🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`
- `🧬️schema/🧬️mutations/🔗️.graphql`
- `🧬️schema/🧬️mutations/🔣️.json`
- `🧬️schema/🧬️mutations/🛰️.proto`
- `🧬️schema/🧬️mutations/🟦️.ts`
- `🧬️schema/🧬️mutations/🦀️.rs`
- `🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`
- `🧬️schema/🧬️mutations/🧷️set-slot-pins/↩️inverse/🦀️.rs`
- `🧬️schema/🧬️mutations/🧷️set-slot-pins/🔣️.json`
- `🧬️schema/🧬️mutations/🧷️set-slot-pins/🔺️diff/🦀️.rs`
- `🧬️schema/🧬️mutations/🧷️set-slot-pins/🦀️.rs`
- `🧬️schema/🧬️mutations/🧷️set-slot-pins/🧪️tests/🧫️fixtures/📏️packed-slots.json`
- `🧬️schema/🧬️mutations/🧷️set-slot-pins/🧪️tests/🧷️pins/🟦️.ts`
- `🧬️schema/🧬️mutations/🧷️set-slot-pins/🧪️tests/🧷️pins/🦀️.rs`
- `🧬️schema/🧬️mutations/🧷️set-slot-pins/🧬️schema/🔣️.json`
- `🧪️tests/🧫️graph-fill-envelope/🔣️.json`

## 3D view: what wgpu would need for incremental updates (for a decision; renderer not edited)

**Read this first: size comes before increments.** The wgpu world bridge refuses a scene with more than 1,024 instances (`WORLD_INTERACTION_OBJECT_CAPACITY`, checked by `world3d_scene_instance_interactions_are_bounded` in `♾️infinite/🌍️world/🎛️host/🔄️sync-and-overlay/🦀️.rs`, fault `Capacity`), and one snapshot holds at most 256 pages of 42 instances (about 10,000). wfc3d draws one instance per solved slot plus one per edge, so a few hundred slots can exceed it. No delta changes that. The bridge's own comment says a bridge fault quarantines the surface; this was read, not reproduced.

**Today.** `World3dSceneBridgeCursor` digests and parses the whole `instances_json` and republishes a whole snapshot. `instances_delta_json` is only logged by length.

**For deltas, in `🧰️framework`:**

| File (below `🛍️products/💻️os/🔨️modules/` unless noted) | Change |
|---|---|
| `♾️infinite/🌍️world/🌉️bridge/🦀️.rs` | keep the parsed instances and their lane revision between builds |
| `♾️infinite/🌍️world/🌉️bridge/🎞️scene-bridge/🦀️.rs` | stage `instances_delta_json`; when `base` matches, patch the held list instead of parsing; publish as now |
| `♾️infinite/🌍️world/🎛️host/🔄️sync-and-overlay/🦀️.rs` | the parse phase takes either path, with the same bounds |
| `📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎯️targets/🧊️wgpu/🦀️.rs` | keyboard cursor re-reads the whole list on change |
| `🔨️modules/🖱️ui/🎬️scene/🌍️world3d-snapshot/🦀️.rs` | only if page rewrites must shrink too: a patch page kind |

A shared fixture for "base plus delta equals the full list", read by the TypeScript residency and the Rust bridge, is the test.

**What it would buy.** Only the JSON parse is saved unless snapshot pages are patched. The host rule (`advanceWorldInstanceResidency`) applies a delta only when no record is added or removed, so a tick that adds a solved slot still takes the full list in both renderers. Real savings need insert and remove in both, plus a contract rule that lets the producer leave out `instances_json`.

**Risk.** The bridge serves every 3D plugin, a fault hides the surface, and a missed revision shows stale geometry without an error (guard: full list whenever `base` differs). The retirement ladder must also release the held list.

**Recommendation.** Do not do the delta alone. Decide first whether wgpu must draw large WFC documents. If yes, the work is a batched instance path (one draw per tile mesh with packed transforms) and larger interaction capacities, and the delta belongs in that design. If no, the editor should say how many slots the view shows instead of letting the surface fault.

## Document cap removed, multi-slot edits (patch `wfc3d-slot-edits.patch`, applied)

Both earlier patches (`wfc3d-large-documents.patch`, `wfc3d-keep-solution.patch`) are applied too; statements above that the second one is only prepared, or that SQLite and the op form belong to another agent, are superseded. Nothing in Rust from any of the three is compiled. Generator: `wfc3d-slot-edits-build.py`.

### What the 4,096 gate protected

Only the time of the single reducer step. The reducer does not copy the document (no memory bound), and the undo size has its own store limit of 65,536 rows per edit. The extent is now 1 for every route; `WFC_3D_RETAINED_WORK_ITEMS` is only the declared contract value.

### What changed

- New mutation `set-slot-restrictions` (binary tag 23): palette of tile sets plus one word per slot; its inverse is one operation of the same kind.
- `pin-slots`, `restrict-slots`, `release-slots`, `keep-preview` are planned by `Wfc3dSlotEdit` in steps of 4,096 named ids or slots, with a progress frame between steps; the job can be cancelled between steps. One emission, so one undo step. Up to 16 slot changes stay single-slot operations; more become at most one packed pin and one packed restriction operation.
- The inverse of `delete-tile` uses the same two packed operations beyond 16 slot changes, so deleting a tile used by tens of thousands of slots no longer exceeds the row limit.
- SQLite for `wfc3d` stores snapshots only, so neither packed mutation needs a change there.
- Text and binary round trips of both packed mutations (3 and 65,536 slots, tag bytes, original receiving) are in the io unit tests.

### Parts that still need the whole document

| Part | Cost |
|---|---|
| Store preparation (framework): diff, inverse and apply of one operation in one turn | one pass plus one copy of the document per operation; a single edit on 65,536 slots pays this once, a 16-change edit up to 16 times |
| `Wfc3dSlotEdit::finish` | one SHA-256 over all slot and tile ids and one base64 pass, in one step |
| `setActiveExample` | one operation per row of the old document: a very large document is refused by the row limit and costs rows times document. Not fixed |
| `ListDelta::inverse` (framework) | a linear search per modified row (rows times list length). The cold apply path does not call it; I did not check other callers |

### Limits found

- A packed operation that is authored forward is capped at 258,048 bytes. This does not apply to undo: the store checks only forward operations (`for_gesture_iter`), and an inverse never travels. An earlier line here claiming that an undo with many different restriction lists would be refused was wrong. Equal lists are already shared (the inverse carries each distinct list once). The one byte ceiling on undo is the whole edit's canonical JSON, 16 MiB, checked while the edit is prepared, so an edit that is accepted can always be undone.
- The planner test counts work units (ids and slots read per step, patches per operation). It does not answer whether one store turn that diffs and applies 65,536 pins stays within the declared 7,500 µs; only a timed run can.

### Tests

- New: `set-slot-restrictions` law (Rust and TypeScript), slot-edit law (`🪜️slot-edit.json`, Rust and TypeScript), 65,536-slot planner test, delete-tile undo on 65,536 slots, two mutation vectors replayed by the Python reference.
- Changed: mutation unit test (24 kinds, one fixture row, two committed vectors); mutate feature (the new row in both tables); Python reference (the new mutation and the compact `delete-tile` inverse, needed to mirror the Rust one); mount contract and oracle manifest (the new kind). Each only because a mutation kind was added.

### What ran

- On a copy identical to the tree (compared file by file after applying): 16 TypeScript test files, 66 pass, 0 fail, with the pinned bun runtime.
- Python reference on the tree: 33 mutation vectors replayed (after state, refusal, inverse) plus the compact `delete-tile` undo. The one mismatch reported by the throwaway checker is the older `keeps-the-default-solver` vector, which records a no-op as `rejected`; the checker, not the vector, is wrong there.
- `repo test-file` on the tree did not finish: no result after 580 s, then my wrapper ended it.

## 3D scene paging (patch `wfc3d-paged-scene.patch`, applied, not compiled)

- Editor preview and viewer publish the scene lanes as window resource pages when the renderer asks for them (`preview_surface`), inline otherwise.
- A generation without an earlier one sends no delta any more (`delta_lane` answers `None` for base 0; the viewer sends none; `instances_delta_json` is gone). Chained ticks still send changed records only.
- Changed tests: the two assertions on the full generation and `the_delta_lane_agrees_with_the_authoritative_instance_set` are replaced, because that lane no longer exists; the chained-lane test unwraps the `Option` and expects `None` for base 0; four viewer test calls pass `None` for the new paging argument.
- New: lane fixture `🚚️lanes.json` with a Rust test and an oracle on the React host's `advanceWorldInstanceResidency`; a 10,000-slot paged-surface test (Rust, not run).
- Dry run clean; on a copy with the patch, 67 TypeScript tests in 17 files pass. Not proven: that it compiles, that the resident surface budgets carry large documents end to end, and anything in a browser.


## Replace content (applied, not compiled)

Patch `wfc3d-replace-content.patch`, generator `wfc3d-replace-content-build.py`, applied while test run pid 85899 was still waiting. The shared form is in `production-contract.md`, "Replace content".

- **Cause.** `setActiveExample` wrote one operation per old row and per new row. Each costs a document copy, and a large document passed the 65,536-row edit ceiling.
- **Now.** One `replace-content` operation (tag 24), one inverse, one undo step. Limit: the replaced content plus the operation must fit the 16 MiB canonical edit (65,536 slots fit; with some 100,000 or more edges they do not).
- **Packed-form switch.** `WFC_3D_SLOT_EDIT_LEAVES` stays at 16. Lowering it was tried and reverted: mergeable single-slot edits matter more in a multi-user editor than fewer passes.
- **Changed tests, one reason each.**
  - Mutation unit test: 25 kinds, one new table row and two new committed vectors.
  - Mutate feature: one new row per table.
- **Added.** Leaf, two vectors, a 65,536-slot replace-and-undo test, oracle entry, Python reference diff and inverse.

**Ran:** 17 TypeScript test files, 67 pass, 0 fail (copy identical to the tree, pinned bun). Python reference: 35 vectors, the one report is the known checker artefact on `keeps-the-default-solver`. **Not run:** any Rust. The new binary receiving code (`WireContent`) and the content derives are the parts most likely to need a fix on first compile.

## Compile review by reading (run 85899 still waiting)

Fixed:
- The replace-content test used `examples::tower_stack`, which the mutations crate does not re-export. It now replaces a 65,536-slot document with `two_room_corridor`.
- `semio-framework-hash` was missing from the artifact workspace's `[workspace.dependencies]`.
- The snapshot crate's new dependencies (`semio-framework-hash`, `semio-framework-io-base64`) were missing from the artifact and bridge `Cargo.lock`. A script then compared manifests and lock over 575 crates with no difference.
- The shared schema document index lacked the `replace-content` and `set-slot-restrictions` leaf ids. Both entries were added by hand.

Checked by script: every crate of the artifact declares the external crates its modules name (the mutation bridge was not covered).

Read, no further fault found: `WireContent`, exhaustive matches over the mutation enum, module re-exports and builder paths, fill parts and `drain_changed` use, batch commands, scene cache, paged surface.

Reading is not compiling: the run decides.

**Ran after the revert:** 17 TypeScript test files, 67 pass, 0 fail. Python reference: 35 vectors, the one report is the known checker artefact on `keeps-the-default-solver`.

## Check against grid3d's first full run (by reading, run 12783 not yet compiling)

- **Labels.** A scan of every wfc3d mutation schema, with the reader's rules, found one gap: `viewMode`, its three options and `neighbourDepth` in the config mutation `change-view`. Added `x-semio-ui` in English and German, with the wording of the action form. The media and restart unions are labelled.
- **Fixture paths.** Every literal `fixture_text!` and `include_str!` of the artifact's crates resolves.
- **Artifact panel.** The four windowed sections are all non-empty in the example the test uses, and every UI test admits the arena. The solver section is plain `.section` with five fixed rows; no test asks it for a window.
- **Payload law.** `replace-content` and `set-slot-restrictions`: descriptor keys, labels, one declared inverse row, and inverses that return instead of failing on the refusal vectors. No fault found by reading.
- **Counts.** Batch cases and the example picker test agree with the 16-slot switch and `replace-content`.

## Switch to the new inference interface (23 December, not compiled)

Steps of `inference-switch.md`, origin `g1-m14`. Twelve files were older here; every removed line of their diffs was part of the switch or, in one editor test, a stale expectation, so the fetched versions were taken whole. `Cargo.lock` stayed ours.

- The job now implements `RetainedInferenceJob` and the subset root publishes `wfc3d_inference_service()`. The request holds `seed` and `checkpoint` plus the headless `snapshot`.
- **Changed test, reason.** Editor picking test: a selection holds targets (`slot:room-a`), not bare slot ids, which is what `selectable_ids` reads.
- **Added with the switch.** The declared-action law for editor and viewer, the config view-change test, and the description of `change-solver` in the graph window.
- No use of `PACK_BASE64`, `ArtifactDocumentPayload` or `settled_snapshot` is left.
- TypeScript: 17 test files, 67 pass, 0 fail. Manifests and lock agree. No Rust was built.

Files:
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🔨️modules/🏠️host/💡️inferences/🦀️.rs`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🔨️modules/🏠️host/💡️inferences/🏭️factory-and-solve/🦀️.rs`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🔨️modules/🏠️host/💡️inferences/📜️contract-and-request/🦀️.rs`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🔨️modules/🏠️host/💡️inferences/🔁️job-lifecycle/🦀️.rs`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🔣️.json`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs`

## Test of the solve service (applied, not compiled)

`partial` now stops at `WFC_3D_PARTIAL_MAXIMUM_TEXT_BYTES` (512 KiB of slot and tile text as JSON writes it, so escapes count); `cells` keeps the true counts.

Four tests in the host inference unit tests (compiled by the editor crate): pack with pin and restriction and a replacing seed; partial names decided slots only and grows to all; a 600-slot document with quoted ids whose raw text is below the limit and whose written text is above it; checkpoint resume and refusal of an unreadable pack. The checkpoint is the final state of a direct run, not one taken mid-run. The tests drive the job through the job protocol, as grid3d and wfc2d do, so the mapping inside `turn` is not exercised.

Added after it (not compiled): two tests through `RetainedInferenceJob::turn`. A whole run sees a checkpoint with cells still open, completes with the direct run's result, and a second job resumed from that mid-run checkpoint completes with the same result. A run whose turns observe cancellation gets `Refused`. This closes the two gaps named above (`turn` mapping, mid-run checkpoint).

## First full test run (2026-12-23): 12 failures fixed (the packed binary round trip is not mine)

Not compiled or run after the fixes.

| Test | Cause | Kind and fix |
| --- | --- | --- |
| graph `window_identity_is_the_shared_contract` | `change-solver` is the tenth graph command | wrong expectation: 9 to 10 |
| graph `the_scene_changes_between_the_steps_of_a_run` | the `Debug` form of a built node does not show its paged children | wrong test: compares the projected trees |
| inspection (2 tests) | same, and the tree was dropped without retiring its arena pages | wrong test: projects and retires |
| viewer `mounted_viewer_uses_current_cache_and_authored_pins` | the shared fixture still said "Angelegte Fixierungen"; the glossary says "angeheftet" | wrong expectation: fixture `🧪️tests/🧫️viewer-preview` |
| `a_batch_command_without_a_slot_is_a_named_fault` | "collapse selected" asked for a window before it looked for a slot | real fault, fixed in `🧺️batch-commands`: the selection is checked first |
| `selecting_neighbours_and_changing_the_view_leave_the_document_alone` | a fill run needs a window since the window fix | wrong test: the scope names a window |
| `every_document_command_dispatches_to_exactly_one_mutation` | `set-slot-restrictions` and `replace-content` have no command of their own | wrong expectation: named in the list |
| `every_declared_action_has_a_handler` | the new framework law did not skip `setActiveTool` and `setActiveUtility`, which the framework handles with its own reserved jobs | real fault in the law (`👯️paired-apps-history-and-convergence-laws`), fixed there |
| `the_example_picker_is_one_undoable_edit_and_never_a_silent_reload` | the authored document cut the slots and kept their edges, which `replace-content` refuses, so its undo did nothing | wrong test: the edges are cleared too |
| preview scene `a_view_on_the_selection_ghosts_or_drops_what_is_farther_away` | slots are in id order now, so the first slot is the middle one and reaches all others | wrong test: selects `room-a` |
| `completed_live_preview_...` | the preview draws the assignments of the tick, which list every decided slot; the trace is history and no longer overrides them | wrong expectation: renamed to `a_live_preview_shows_the_assignments_of_its_tick_and_never_its_trace` |

Open: `wfc2d` still lays the trace of an unfinished run over its assignments (`👀️collapse-view`); its test expects that. The trace in the wfc3d tick payload now draws nothing.

## Cancel during compilation (2026-12-23)

`begin_close` closed only `restore` and `child`, so a cancel while the model was compiled was lost and the solve ran on. As in grid2d, it now sets `closing`, and the next step without a running engine job ends as cancelled. Files in `🔨️modules/🏠️host/💡️inferences/`: `📜️contract-and-request`, `🧮️job-core`, `🔁️job-lifecycle`, `🧪️tests/🔬️unit`. New test `a_run_cancelled_while_the_model_is_compiled_ends_as_cancelled`. Not compiled or run.

## Round trips of the solve (2026-12-23)

The law `a_whole_solve_grant_settles_the_inference_in_a_bounded_state_walk` (fixture `🧪️tests/🧫️fixtures/💡️inferences/⏱️relay-crossing-grant-law.json`, 16x16 slots, 16 tiles) drives the headless job: at most 48 returns, at most twice the headless native time. Changes: the headless adapter turns `publish_intermediate` off (child and restored engine job get terminal publications); the served job keeps its checkpoints; `preview_due` counts units only on a spent turn; the output is written by `encode_turn`. The stale note on `encode_one`, which said a looped second page admission faults the job, follows bitmap now. Not compiled or run.

## Pins and restrictions (2026-12-23, production-contract.md)

A pin no longer lifts a restriction. Pin one slot, pin several and keep preview refuse the whole edit with `wfc3d.slot.tile-excluded` (parameter `count`, English and German); replace-content refuses a slot pinned outside its restriction (Rust and Python oracle); the inspector lists an excluded candidate as unavailable without a pin button. Restricting a pinned slot so that its tile is excluded still releases the pin (a visible edit of the restriction, as grid2d does).

Changed tests, one reason each:
- batch vector (`🧺️batch.json`, Rust and TypeScript models): the case that expected the lifted restriction now expects a refusal; added a two-slot refusal, an allowed pin and a refused keep.
- `restricting_every_pinned_slot_of_the_largest_document...` (was pinning): a pin changes one field now, so the two-field packed path is exercised by a restriction.
- slot-edit law test: its two-changes-per-slot cases restrict pinned slots instead of pinning restricted ones, for the same reason.
- new: `a_pin_past_a_restriction_is_refused_whole`, `an_excluded_candidate_is_unavailable_instead_of_pinnable`.

## Labels, candidate wording and single-language messages (2026-12-23, not compiled or run)

- **Instance labels:** neither host draws them. Nothing in wfc3d depends on them: counts, restriction, contradiction, active and taken-back are annotations, which both hosts draw (leader text, and dot, cross and ring markers; markers have no drawn text). Slot names were visible nowhere in 3D; a selected slot now carries its name in its leader. Edge relations show in the inspector and the graph.
- **Legend:** the summary inspector has "Reading the graph / Den Graphen lesen", one row per shape or sign.
- **Candidates:** the list is the propagated domain of the authored document (pins, restrictions, rules) before any search. It now says so ("Possible after propagation", plus a basis row). "Candidates left" keeps showing the count from the search.
- **Fault found:** the inspector compared the search's wave (slot ids) with edge ids, so "narrowed just now" never showed. Fixed, with a test.
- **Messages:** codec refusals in the SQLite (Rust and TypeScript), snapshot schema, native text and binary paths were English only; 76 literals are now "en / de". `wfc3d.retained.route` and `wfc3d.node-graph.row` had no localized notice. Mutation diff messages stay English: the shell shows the text of their `mutation.*` code.
- **Tests added:** three in the inspector unit tests (legend in both languages, candidate basis, narrowed neighbour), one in the scene unit tests (selected slot is named). No existing test changed.

## Bounded candidate lists (2026-12-23, not compiled or run)

- wfc2d's fault does not occur in wfc3d: the tick publishes counts only, taken from the full domains, and the inspector propagates its own full domains (`domain()` / `domain_masks()`). No published candidate list is read as a complete set.
- The one shortened list is the names in neighbour and end rows (8). It now reads "and n more / und n weitere" instead of "+n", with a test for twelve candidates.

## Contradiction mark against the count (2026-12-23, not compiled or run)

- The search publishes after it has rewound, so a slot could read "contradiction: no candidate left" beside a count above zero. `PreviewMarks::taken_back` now decides: scene and inspector say "Contradicted, taken back · n possible again / Widerspruch, zurückgenommen · wieder n möglich" (warning tone, sign ✕ ↶), and "no candidate left" only at zero. The legend has a row for each.
- Tests: a fill run on a ring of three slots with two tiles that must differ checks mark and count of every published step; one scene and one inspector unit test cover both counts.

## Undo and merging with several users (23 December, final rule; written by reading, not compiled)

- Packed operations take the form in `production-contract.md`. `pin-slot`, `unpin-slot`, `restrict-slot` and the packed operations skip stale targets with `mutation.partial`; restrictions release an excluded pin and name it.
- Delete-tile inverse restores restrictions before pins (the new pin check in `diff` would otherwise skip pins).
- Commands stay strict: `PinSlot`, `UnpinSlot` and multi-slot commands refuse a slot that is not in the document (`wfc3d.slot.unknown`, count, English and German). Keep-preview with named ids that match nothing is refused instead of keeping everything.
- Two diagnostics had a level the store does not admit (`mutation.invariant` as `Error` in the packed diffs); now `Fatal`.
- Open: `create-slot` still refuses a slot whose pin or restriction names a deleted tile, instead of applying the slot without it.

Changed tests, reason for each:
- 5 set-slot fixture mutations: new payload fields; their before, after, diff and outcome files are unchanged.
- `restrict_slot_canonicalises_refuses_and_warns` (renamed `..._skips_and_warns`): a stale target is now a warning.
- Batch vector, restrict case: 2 mutations instead of 3, the release is part of restrict-slot. Its TypeScript model counts accordingly.
- Large restrict test: 1 mutation and 2 inverse rows, same reason.
- Slot-edit law test: the two-changes-per-slot case uses Release, since Restrict now writes one row per slot. The law file is unchanged.
- Packed, codec and aggregate tests: new builder signatures.

Added: stale-slot law (Rust and TypeScript), replay with a second user, delete-tile undo and redo, released-pin naming, unknown-slot refusal.

Run: Python oracle replayed 35 vectors (corrected below: `restrict-slot/refuses-an-unknown-tile` failed then), inverses of the 6 packed or positional vectors restore; TypeScript 18 pass, 0 fail. No Rust was compiled.

### Last round (rule 2 corrected)

- `create-slot`, `create-tile`, `create-rule`, `connect-slots`: the insert position in the payload is a hint, rows are placed by id. A second `connect-slots` of the same pair under the same id warns `mutation.no-op`.
- Positional pins and restrictions on a changed layout: nothing applied, `Warning` `mutation.partial`, "solve or select again" in English and German.
- Changed vectors, reason: `set-slot-pins` and `set-slot-restrictions` `refuses-a-changed-layout` and `restrict-slot/refuses-an-unknown-tile` now declare that warning; the last one was missed in the previous round.
- Added `undo_beside_another_persons_edit_keeps_replicas_converged` (shared law; dependent, independent, two added slots). Not compiled or run.

### Compile check before the confirming run

`check --workspace --all-targets --keep-going` on the frozen copy is clean (exit 0). Fixed: the cancel and grant tests read private fields of `Wfc3dInferenceJob` (new `position`, `has_engine_job`, `without_intermediate_results`); `skipped_notice` moved to `pin-slot`, whose crate lies below `set-slot-pins`; one `&&Wfc3dMutation` in the replay test. No test has run.

### exportMedia in the declared-action test (24 December)

`every_declared_action_bridges_through_command_from_action` now stages every choice argument with its first declared option and `importMediaFile` with a small file. Reason: the new `exportMedia` needs `format`. Written only, not compiled or run.

### Check in tree2 (24 December)

Duplicated test block in `🚪️io/🧪️tests/🔬️unit` removed (both copies identical); media tests use `.err().expect`. `check --workspace --all-targets --keep-going` with `WFC_TREE=tree2`: exit 0. No test has run.

### Loss notice language, collapsed word, problem files in the browser (24 December)

- The export loss notice is resolved in the command from the view's locale (as bitmap and other plugins do); without a view there is no notice. wfc2d, grid3d, wfc3d live; grid2d in `grid2d-loss-notice-language.patch`; bitmap already did this.
- wfc3d says "Festgelegt" for the collapsed state in graph, inspector, legend and run reason.
- Changed tests, reason: media and wfc2d dispatch tests pass the new locale argument; one loss-notice test per editor added. No Rust compiled or run.

### Collapsed word and loss data (24 December, later)

- The collapsed state is "Kollabiert" in wfc3d again (inspector, run reason, graph window and caption), by decision; wfc2d's "Decided by the solve" for a collapsed slot says "Von der Lösung kollabiert".
- A loss notice without a view (agent interface, programmatic calls) is the framework's notice data (`notices_value`: code, params, both texts). wfc2d, grid3d, wfc3d live; grid2d in its patch; bitmap in `bitmap-loss-notice-data.patch`.
- Changed tests, reason: the graph label and caption expect the decided word; the loss-notice tests expect data instead of silence. Nothing compiled or run.
- Witness test graph lines expect "Kollabiert" in place of "Festgelegt", following the product word.

## A refused file says why (24 December, written, not compiled)

Pattern of grid2d. `export_file` and `import_file` return the framework `Notice`; one `REFUSALS` table in `🚪️io/🔀️exchange` (English and German, what is wrong and what to do, `{places}`) feeds the exchange and the editor's fault notices. The fault is the reason's code with its places; its message holds both texts as data. A parser's finding is marked "Technical detail". The loss notice is unchanged.

| Code | When |
| --- | --- |
| `wfc3d.export.format` | a format that is not offered |
| `wfc3d.export.nothing-placed` | a mesh or picture with no placed slot |
| `wfc3d.export.encoder` | a writer failed |
| `wfc3d.export.too-large` | the file does not fit one download |
| `wfc3d.import.extension` | neither .json nor .txt |
| `wfc3d.import.encoding` | not UTF-8 |
| `wfc3d.import.json` | unreadable JSON |
| `wfc3d.import.text` | unreadable text, with the line |
| `wfc3d.import.document` | another document schema |
| `wfc3d.import.member` | a member the document cannot hold |

The former `wfc3d.media.*` codes are gone. Cases: `refused` in the exchange fixture (one per import reason, checked in both languages and as data), the two export refusals in the unit test, and a law that every row fills its places in both languages. Encoder and size limit have no triggering case, only the law.

### Full run 20261224T033049798Z (24 December)

506 passed, 1 failed, 2 ignored, 26 test programs. Failure: the whole-solve crossing law. Cause by reading: `preview_due`, `finish_child` and the restore turn published parent previews although `publish_intermediate` was off (grid3d gates all three); the time-based preview made the count depend on machine speed. Fixed (`announce_stage`), and the law now prints crossings by stage. Not yet rerun.
- Added `pinning_every_slot_takes_bounded_steps_and_one_packed_operation_up_to_the_largest_document`: the renamed test `restricting_every_pinned_slot_...` had left no command test that pins all slots of the largest document. It also checks the by-id/by-position threshold and redo. Not compiled or run.

## Mounted fill run tests (24 December, written by reading, not compiled or run)

Tests: `✏️editor/🧪️tests/🎞️mounted-run/🦀️.rs` with `🧫️fixtures/🎞️mounted-run/🔣️.json` (4x4x6 slots, three compatible tiles): live repaint, pause and resume, step, cancel, edit during a pause, pin during a pause. Each app has its own instance id, because folds and run records are process-wide. No third-party oracle for these.

Product faults found by reading and fixed:
- **Preview ran one tick ahead of the run.** The job folded a tick when it published it; the framework receives it a turn later, and not at all while paused. A paused view showed the next decision and the first step changed nothing. `Wfc3dFillFolds` now holds the latest tick aside and folds it when a reader holds that revision or the job publishes past it.
- **A cancelled run stayed keepable.** `Wfc3dShownAssignments` kept its decisions, so keep preview (and a later partial collapse) used an unseen, cancelled result. The job now puts the earlier record back when it closes without completing.

- **Keep preview could pin one decision more than shown (closed).** The shown record is now written only where the fold takes a tick (reader holds it, job publishes past it, completed run closes), so picture and commands read the same ticks. A partial collapse captures the held tiles from that record when it is asked for (`Wfc3dRunScope`), because the replaced run's close restores the earlier record before the new job exists. Tests: `keeping_during_a_pause_pins_exactly_what_is_shown` (with one undo), `a_partial_collapse_during_a_pause_holds_exactly_what_is_shown`; two fill-crate tests take the new scope type.

Checked by reading: keep stays one packed mutation and refuses excluded tiles; the final tick is a keyframe that resolves to itself (parts: folded on the last part), so the finished picture is complete (asserted in the resume test).

wfc2d's `Wfc2dFillFolds` folds at publication too (read only, not changed).

The mounted tests send commands by command address and declared or reserved actions by id (the action route answers `interactive-job.unknown-key` for a command). Added `every_action_the_windows_and_panels_offer_is_accepted_by_the_ui_dispatch`, after grid2d's.

Skip list of `every_declared_action_bridges_through_command_from_action`: the `toolRun*` verbs are reserved framework actions that never reach `command_from_action` (now skipped by `is_tool_run_action_id`). `commit-fill` does reach it and was skipped only for lack of arguments; it is bridged now.

To check in the run: one decision per step (`decided` + 1), a paused run stays paused without a job after an edit, the abort answers `closeJob`, `maximum_turns` covers 96 decisions. The fill fold and ledger tests belong to `semio-s-artifact-wfc-3d-fill`, so run that package too.

## First mounted run (137 passed, 6 failed): fixes, written, not compiled

- **Product:** solve and collapse selected during a live or paused run did nothing: the start is refused as busy. They now add a resume hop, and the live job takes the newer request (`Wfc3dRunScopes::request`), keeps its tick numbering and closes the old engine job with the run.
- **Product:** the headless commit wrote one retained chunk per slot (`EncodeCommit` 32 crossings, about 4 KB in all). It now fills chunks of 12 KiB, as grid2d does. The result format is unchanged.
- **Tests:** the retained result is the transient itself (`cells`); framework-reserved verbs (`copy` and the rest) are skipped by `is_framework_reserved_action_id`.

## A new request while a solve is live (contract of 24 December), written, not compiled

One run per view: commands address the view's preview window. A live run takes Collapse Selected and widening Solve with every shown slot kept; Solve on an unlimited run only resumes. A kept contradiction has its own reason (`kept-contradiction`), a request during a cancelled close answers `wfc3d.run.closing`, and a served request is forgotten. Mounted cases: the partial collapse (now with a decided slot selected) and `solving_during_a_paused_partial_collapse_widens_and_keeps_what_is_shown`. Open: the run panel and toolbar start on the focused window, so from the graph window they can open a second lane (framework). Closing notice and kept contradiction have law cases below the mounted level (command refusal, job close flag, step reason).

## The shell's camera (written, not compiled)

The World3D host reports a camera gesture as `setCamera` `{windowId, camera: {position, target, zoom, up?}}` and only if that action is declared. It is now a View action of wfc3d, turned into the persisted orbit (`OrbitPose::looking`), so the published camera equals the reported one and survives ticks and reloads; no document edit. The pitch limit moved to the pole minus 1e-4. Tests: `the_shell_camera_is_kept_and_published_back_unchanged` (`🧫️fixtures/🎥️shell-camera.json`), mounted `a_camera_turned_during_a_solve_stays`. Open: `zoom` is not kept (the pane is perspective), two preview panes share one orbit, the viewer declares no `setCamera`, and there is no fit-to-view action for this pane.

The mounted camera case now waits for the pose (bounded by `maximum_turns`) and prints the turns, run state and decisions at arrival. The preview cannot paint a stale pose: the camera is built from the config on every render. To check in the output: by reading, `advance_typed_operation_publication` returns early whenever the tool run made progress in that turn, so a command sent during a solve may publish only when the run pauses or ends. No jump results (the published camera does not change meanwhile), but it would be a framework fault.
