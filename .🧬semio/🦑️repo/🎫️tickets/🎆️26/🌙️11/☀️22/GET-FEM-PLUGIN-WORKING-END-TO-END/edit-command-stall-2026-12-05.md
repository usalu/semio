# FEM Edit Command Stall, 2026-12-05

## Status

The browser stall (symptom 1) is not reproduced natively and not fixed. The "original granted handback" failures (symptom 2, 12 tests) are fixed. The remaining native failures and slow tests are in peer-owned retirement and time-travel code.

## Fixed

1. `🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🦀️.rs`: `ArcLease::retirement_cold_release` quoted the payload through its cold quote, then released it with `drop(payload)`. Dropping an unretired `Fem2dSnapshot`/`Fem3dSnapshot` drops its `SealedShared` node and material lists as last owner, which trips the debug law "sealed source requires original granted handback" (release builds leak silently). It now calls `payload.retirement_cold_release()`, which retires each sealed field through its issuer. This is the reported `sealed source requires original granted handback` in `add_nodal_load`, `add_node`, `remove_selection`, `set_analysis_settings` (2D and 3D). The peer staging change (`BoxedOriginalSourceStaging`, `ResidentOriginalSource`, `source_admission_birth`) is purely additive and has no callers outside the framework crate, so it is not the cause.
2. `✏️s/.../🌐️any/✏️editor/🧪️tests/🕰️history-undo-and-alternatives/🦀️.rs`: the cascading delete test held `before` and `deleted` snapshots past `close`, so they became last owners. They now go through `Fem2dSnapshotRetiring`.

## Before and after (per-test runner, 60 s cap, 4 workers)

| Target | Pass before | Pass after |
| --- | --- | --- |
| 2D editor (`each/2d.txt`) | 218 | 224, plus the cascade test fixed afterwards (225) |
| 3D editor (`each/3d.txt`) | 203 | 210 |

Logs: `🗑️generated/stall-2026-12-05/` (`before-*.txt`, `after1-2d.txt`; 3D after is `🗑️generated/native-2026-12-05/each/3d.txt`).

## Still failing (not caused by the handback law)

- `conflict_history_edits_end_to_end` (2D and 3D): `historyEditRestore` faults with `original snapshot issuer tickets must close before accepting another source`, raised by `TimeTravelStoreState::snapshot_custody_available` (`⏪️time-travel/🗄️store-state/🦀️.rs`). A peer rewrote `settle` there at 04:41 (counts only what is retiring) and the refusal persists. Turning the refusals in `step_preview`/`step_replay` into Pending/Unfunded did not change the outcome (tried and reverted).
- `fem{2d,3d}_replacement_while_the_edit_operation_is_unsettled_reaches_ready`: `original projection frame and answer must return before its inputs` from `🧬️retained-clone/🔗️source/🎟️admission/🦀️.rs:85`. This is the peer's in-progress snapshot-read source staging; the replacement load closes a source whose projection frame was not returned first.
- `a_section_patch_the_diff_guard_rejects_commits_nothing` (2D and 3D): the guard does not reject, so `patchSection` commits (peer is editing `🧬️schema/🛡️guards`).
- `remove_selection_mounted_publication_is_atomic_for_cascades_and_protected_referrers_3d`: lifecycle failure on settle.
- `every_declared_fem*_verb_acts_or_refuses_by_name`, `mounted_camera_and_interaction_presence...`: the close of `RetainedFields/history_view` makes no progress for 4096 idle turns.

## Hangs

`results_settle`/`results_window` laws, gumball laws and `history_edits_end_to_end` do not finish in 60 s, nor in 500 s for `a_settled_first_solve_closes_cleanly_2d`. A stack sampler (`scratchpad/stacks.py`, dbghelp StackWalk64 on the live process) showed the test thread alternating between the fixture caller's return-birth service (`UiArenaFixture::new` on every `render`) and `MeshJob::new_bounded` pages of the first solve. The working set stays at 15 MB at 100 percent of one core, so this is a debug-build compute loop, not a deadlock; whether it ever finishes was not established.

## Browser stall hypothesis

The wasm was built at 01:28; the peer's `settle` change in `store-state` landed at 04:41. The old `settle` required two free snapshot alias slots and no closing issuer tickets on every stage settle, even with nothing to retire; a ticket still closing from the previous commit would refuse every later settle with a WorkLimit refusal that does no work, which matches `plugin.command-stalled` (pending, no work, no retained stock moved). This is a hypothesis only: no native test covers a first edit followed by a settle, and rebuilding the wasm (1 to 2 hours) was not done. Next step: rebuild with `fem-wasm-pipeline.sh` and probe the inspector edit.

## Round 2 (native, 2D lane `C:\t\fn2`, 3D lane `C:\t\fn3`)

Method: temporary `eprintln!` probes (all removed again), per-test runner `native-fem-each-2026-12-05.sh` (150 s cap), stack sampling for the livelock. Logs and probes: `🗑️generated/stall2/` (`before-each-*.txt`, `final-each-*.txt`, `b2.sh` build helper).

### Root causes and fixes

1. `conflict_history_edits_end_to_end` (`historyEditRestore` refused "issuer tickets must close before accepting another source"). Probe at the refusal: aliases empty, `snapshot_issuers` taken, `snapshot_issuer_close = [ticket in flight, not started]`, `head` still to retire. The retirement pump closes the store's two issuer handles as soon as the alias slots drain (`♻️retirement` line `snapshot_issuers.take()` -> `snapshot_issuer_close`), and `settle` (called synchronously at the end of every action dispatch, so a refusal there faults the command) refused while those tickets were still closing. Nothing needed the refusal: `retire()` re-borrows a fresh handle from the store. Fix: `⏪️time-travel/🗄️store-state/🦀️.rs` no longer refuses on open issuer tickets (`snapshot_custody_available` keeps only the free-slot count), and `⏪️time-travel/♻️retirement/🦀️.rs` only takes the new issuers into `snapshot_issuer_close` while that array is empty (demand and step agree), so the in-flight tickets drain first and the next source is admitted meanwhile. 2D and 3D, both exes: green.
2. `declared_verbs` / `mounted_camera...`, "close makes no progress at RetainedFields/history_view". The diagnostic names `close_rung()`, but the quote (6673 B) and the state (`original typed command=true`, `typed_production=true`) show the real frontier is the typed command source (`close_rung_now` redirects to TypedOperations while it is pending). A declared verb whose command birth is refused leaves a construction failure untaken; `OriginalConstructionAdmission::take_failure_into_step` posts `ORIGINAL_CONSTRUCTION_FAILURE_ITEMS = 4` items, but a lifecycle step is funded with exactly one item (`original_lifecycle_grant` clamps `maximum_items` to 1), so `construction_metadata` refused 4096 times in a row (probe: `need=4 ... fits=false grant.maximum_items=1`). Fix: the failure transfer is one atomic move of the Source refusal and its child and now posts one item (`🧵️job/🏭️construction/🦀️.rs`). The close now completes; `declared_verbs` runs to its end (487 s debug) and fails on 20 real semantic findings of the verbs themselves (setCamera staged defaults, translate/rotate/scaleSelection settling silently, identical outcomes for distinct `dx`, `mode`, `loopMode`, `name`, `area`, ...), which are FEM verb work and not engine stalls. `mounted_camera_and_interaction_presence...` is NOT the same cause: the app is idle (nothing pending, close = Begin) while `publish_fixture_presence_roster` waits for an outcome that the maintenance step never produces; unresolved (2D and 3D), see below.
3. `results_settle` / `results_window` / gumball family "hangs". Not a livelock, not the first solve: every `render()` of the fixture opens and closes the real UI arena (`FixtureUiArena::admit` births and closes the process-wide arena page by page, 4 KiB per turn). Measured: about 1.0 to 1.4 s per render in the debug build, 600 rounds per law, ~10 minutes per law, flat memory, 100 percent of one core (the sampled "UiArenaFixture::new on every render"). A law that holds one arena for its life renders in about 2.5 ms (`a_settled_first_solve_closes_cleanly_2d`: more than 500 s before, 23 s after; first SpawnJob arrives at round 80 only because each round cost 1 s). Fix (tests only, no behavior change): `Fem2dApp` (2D context) and `Fem3dApp` (3D `app-2` context) hold a `FixtureUiArena` field for the app's lifetime (the 3D `app` context already did). Remaining slow-but-passing laws: `history_edits_end_to_end` (2D, both exes: 543 s measured, passes; 3D likewise, unmeasured), `declared_verbs` (8 min).
4. `fem{2d,3d}_replacement_while_the_edit_operation_is_unsettled_reaches_ready`. Two layers, both fixed:
   - "projection frame and answer must return before its inputs": `NativeBatchDigest` (store batch digest, run from the displaced-store retirement) closes its `RetainedCloneSourceAdmission` after `project_owned` recorded a non-owning `projection_answer` but before publication; `return_inputs` refused the recorded answer. Fix (`🧬️retained-clone/🔗️source/🎟️admission/🦀️.rs`): `return_inputs` now discards a recorded (not in flight) answer, success or refusal, through the new `discard_recorded_projection` (quoted by `return_demand`); only an answer whose frame is still in flight keeps refusing (that frame is returned by the staged-projection owner).
   - Then the replacement waited forever: the edit's typed operation (`addNode`, AwaitingAck with its page presented) holds a cancellation lease, `ToolCancellationIssuer::renew_scope_generation` waits for strong count 1 (blocker "a live tool lease still aliases the cancellation registry"), and the fixture host never acknowledges the page. A document replacement supersedes the unacknowledged result of a finished edit, so `ToolOperations::admit_document_window_reset` now retires such an operation (`supersede_acknowledgement_waits`, `🧵️instance/👷️jobs/📥️staging/🔁️document-replacement/🦀️.rs`) while the renewal is blocked by a live lease or operation. This is also the native reproduction of the browser replacement stall described in `fem3d-house-switch-stall.md` and a candidate for the browser edit stall (an operation that stays AwaitingAck keeps its lease).
5. Also found and fixed on the way:
   - `reprojection_drives` read the closed `OriginalStoreSlot` through `Deref` during close (panic "live original Store slot remains allocated" once the close got past the time-travel rung): new `OriginalStoreSlot::is_live` guard (`🌱️initialization/🌱️genesis/📦️store/🦀️.rs`, `⏪️time-travel/🧵️instance/📖️ref-reads/🦀️.rs`).
   - A peer left `FRAMEWORK_FAULT_NOTICE_LABELS` at length 110 with 111 rows (`🔨️modules/🎠️kernel/📜️history/🦀️.rs`, broke every build with E0308): length set to 111.
   - Gumball preview livelock (new, real, not a test artifact): `Fem2dPlayApp::retire_preview` and `Fem3dPlayApp::retire_preview` looped `while !owner.terminal_is_empty()` over `close_original_effect_step`, which answers silent `Pending` without progress when the retirement waits on an outside owner (stack sample: test thread inside `retire_preview` -> `ControlledRetirement::next_demand`, one render call never returning, CPU 400 s, working set growing to 780 MB). It now breaks on a turn without progress and falls through to the existing typed `WorkLimit` refusal ("preview retirement exceeds the render turn's grant", the owner is leaked as before). This turns the CPU spin of every streamed gumball/pointer render into a typed failure; it does not finish the retirement. The remaining design work is a cross-turn parking queue for unfinished preview owners (the retirement waits on an owner that only advances between turns). This is the strongest native candidate for the browser pointer-command stall (pointer streams render a gumball preview each tick) and is NOT fixed.

### Changed files (absolute roots omitted: `C:\semio\`)

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel/🗄️store-state/🦀️.rs`, `⏪️time-travel/♻️retirement/🦀️.rs`, `⏪️time-travel/🧵️instance/📖️ref-reads/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌱️initialization/🌱️genesis/📦️store/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🔁️document-replacement/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🎟️admission/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/🏭️construction/🦀️.rs`
- `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs` (array length)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎛️play-app-editor/🦀️.rs`, `.../🧊️3d/.../✏️editor/🖥️play-app/🦀️.rs` (retire_preview bound)
- Tests: `.../◻️2d/.../✏️editor/🧪️tests/🧰️context/🦀️.rs` and `.../🧊️3d/.../✏️editor/🧪️tests/🔬️app-2/🦀️.rs` (arena field)

### Before / after (per-test runner, 150 s cap in "after", 60 s in "before"; the 2D lib exe with 26 unit tests and the 3D lib exe were unchanged and all pass)

| Target | Pass | Fail | Hang (over cap) |
| --- | --- | --- | --- |
| 2D editor, 4 test exes (226 tests), before | 198 | 7 | 21 |
| 2D editor, after | 218 | 5 | 3 |
| 3D editor (232 tests incl. lib and statik), before | 210 | 7 | 15 |
| 3D editor, after | see 3D line below | | |

2D remaining: fail `results_settle::edit_undo_redo_add_region_sequence_settles_2d` (peer data: `fem2d.region.mesh-size-capacity`, mesh size 1 does not fit, smallest 1.065), fail `mounted_camera_and_interaction_presence...`, fail 3x `gumball::*` (now a typed WorkLimit instead of a spin, see 5), hang `history_edits_end_to_end` x2 (passes in 543 s) and `declared_verbs` (8 min, then 20 verb findings).
Fixed in 2D: `conflict_history_edits_end_to_end` (editor_app and editor_app_2), `fem2d_replacement_...reaches_ready`, 17 `results_settle` laws, `result_animation_frame_cost_stays_flat`, `a_section_patch_the_diff_guard...` (a peer's change landed meanwhile), `undo_and_redo_of_a_cascading_delete...`.

## Round 3 (native, 2D lane `C:\t\fn2`, 3D lane `C:\t\fn3`)

### Problem 1: gumball preview retirement parks across turns

The Round 2 break-and-refuse in `retire_preview` is gone (and with it the leaked owner and the typed `WorkLimit` on every streamed gumball render). Measured cause: a preview snapshot costs about 545 one-item retirement steps (each sealed list element is one item), and a render turn under the browser's issued grant (64 items) can never finish one, so the retirement is inherently cross-turn. The old in-turn loop also spent the whole render grant, which left the host nothing for the render tree release (`original fixture render tree release remained pending`).

Design (shared by 2D and 3D, no duplicated mechanism):

- `⚙️engine/🖥️app-surface/♻️preview-parking/🦀️.rs` (new, re-exported from the crate root): `ParkedPreviews<T: RetireOwned>`, a bounded (32) oldest-first queue of `(app instance, ControlledRetirement<T>)`.
  - `retire(instance, preview, cx)`: the render parks the displaced preview, then advances this instance's parked owners inside the render's own `with_original_retirement` scope while they progress, spending at most half of the turn's items (`floor = grant.maximum_items / 2`), so the host keeps the other half for what follows the render. Errors and no-progress turns leave the owner parked; the render never blocks and never refuses.
  - `has_room`: a render finding the queue full paints the committed document instead of creating a preview (graceful degradation, no refusal).
  - `pending`, `demands`, `step`: the maintenance and close side. `step` drives the oldest owner of the instance through `original_lifecycle_effect_step` (one funded item per turn, `plugin_settle_poll`) and drops it once terminal-empty. `Drop` forgets unfinished owners so a thread teardown cannot trip the terminal-empty assertion.
- Both apps (`Fem2dPlayApp`, `Fem3dPlayApp`) hold one `thread_local PARKED_PREVIEWS` and compose it in front of the session hooks: `mounted_job_maintenance_phase/demands/step`, `mounted_deferred_retirement_pending` (so the reactor keeps scheduling idle turns while a preview is parked), `mounted_job_close_demands/step` and `mounted_jobs_terminal_is_empty` (instance close and document replacement drain the queue before the session). `retire_preview` is removed from both apps; `render_with_request_context` creates the preview only when `render_operation_ref()` names the instance and the queue has room.
- No existing framework facility fits: `maintenance_ladder` stage 15 only calls the app's `mounted_job_maintenance_step`/`mounted_job_close_step` hooks and the worker-job parking array holds `BoundedJob` sessions, so the queue lives in the shared FEM app-surface crate and plugs into those hooks.

Two fixture defects made the two undo gumball laws (2D `a_browser_gumball_session...`, `...refreshes_the_tree_under_the_browsers_issued_grant`) look like product stalls once the render no longer failed first:

- `drive_framework_reserved_registry_job_counted` and `settle_framework_reserved_commit` ran every job step and commit unit on the one turn left after the dispatch, so under an armed host grant (64 items) the reserved undo job starved (`reserved-spawn-stall`, `maximum_items: 0`). New `drive_framework_reserved_registry_job_renewing` (`⚛️reactor/💼️jobs/🏛️reserved`), `settle_framework_reserved_admission_renewing` and `settle_framework_reserved_commit_renewing` (`🧵️instance/🔌️plugin-app-impl`) call a caller-supplied `renew` before every unit, the way the reactor issues one turn per unit; the old entry points delegate with a no-op, and `settle_reserved_action_as` (`🧪️testing/🧪️artifact-app-instance-laws/👯️paired-apps-history-and-convergence-laws`) renews with `fixture_next_host_turn`.

### Problem 2: `mounted_camera_and_interaction_presence...` was a fixture defect, not product

The peer roster was `PruneTyped` with a tiny demand and an ample `policy.maintenance` loan, yet every `maintenance_step` answered empty progress. The cause was the shared law context: `publish_fixture_presence_roster` funded all its turns on the single `scope.cx()`, whose turn grant had been spent by the earlier camera, selection and delivery steps of the same law, so the receiving-scope funding in `PeerRosterPublication::receiving_turn` was refused forever (puzzle and sourcing pass only because they hand it a fresh context per app). Fix: the helper renews the fixture turn before every maintenance step (`fixture_renew_turn(cx, turn_fuel, loan)`, like every sibling fixture loop), and the 2D and 3D laws now pass `policy.maintenance` (the roster is maintenance work) instead of `policy.close`.

### Changed files (roots omitted: `C:\semio\`)

- New: `✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/♻️preview-parking/🦀️.rs`; edited `✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🦀️.rs` (module and re-export).
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/.../✏️editor/🎛️play-app-editor/🦀️.rs`, `.../🧊️3d/.../✏️editor/🖥️play-app/🦀️.rs` (parked queue, hooks, render).
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/.../✏️editor/🧪️tests/🔬️unit/🦀️.rs` and the 3D twin (`policy.maintenance`).
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/👥️presence-round-trip-law/🦀️.rs` (turn renewal per roster turn).
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/💼️jobs/🏛️reserved/🦀️.rs`, `🧵️instance/🔌️plugin-app-impl/🦀️.rs`, `🧪️testing/🧪️artifact-app-instance-laws/👯️paired-apps-history-and-convergence-laws/🦀️.rs` (renewing reserved-job drive and commit).

### Per-test counts (runner `native-fem-each-2026-12-05.sh`, 150 s cap, 4 workers; logs `🗑️generated/native-2026-12-05/each/{2d,3d}.txt`, previous in `*-before-round3.txt`)

| Target | Pass | Fail | Hang (over cap) |
| --- | --- | --- | --- |
| 2D editor test exes (226), before | 218 | 5 | 3 |
| 2D editor test exes (226), after | 222 | 1 | 3 |
| 2D editor incl. 26 lib unit tests (252), after | 248 | 1 | 3 |
| 3D editor incl. lib and statik (232), before | 210 | 7 | 4 |
| 3D editor, after | 224 | 4 | 4 |

All 12 2D `gumball::*` and all 11 3D `gumball::*` laws pass, as do both `mounted_camera_and_interaction_presence...` laws (2D 1 s, 3D 1 s). Remaining, all unchanged from Round 2 and unrelated to preview retirement: 2D fail `results_settle::edit_undo_redo_add_region_sequence_settles_2d` (peer mesh-size data), hangs `history_edits_end_to_end` (2D, both exes) and `declared_verbs::every_declared_fem2d_verb...`; 3D fails `remove_selection_mounted_publication...cascades...`, `results_window::add_solid_settles_the_results_3d`, `edit_undo_redo_add_solid_sequence_settles_3d`, `results_window_surfaces_solver_error_without_panicking_3d`, hangs `history_edits_end_to_end` (both exes), `declared_verbs::every_declared_fem3d_verb...`, `results_scene_captions_name_mode_and_factor_3d`.

Browser note: a streamed gumball no longer fails the render or leaks; each tick's preview now drains across maintenance turns (about 545 items per preview), and a saturated queue only skips the preview for that frame. The wasm was not rebuilt.
