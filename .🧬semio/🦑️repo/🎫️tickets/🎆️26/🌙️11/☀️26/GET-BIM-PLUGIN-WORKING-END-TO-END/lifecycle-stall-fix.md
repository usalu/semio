# Lifecycle stall and history receiving fix (status: history fix written, stall located but not fixed)

`F` = `🧰️framework/🛍️products/💻️os/🔨️modules`.

## 1. History tests: "installed operation wire has no original receiving capability" (fixed, not yet verified)

- Raised in `F/🏪️store/🧵️operation-wire/🧳️replacement/🦀️.rs:34`, on the replay-initialization path of a history edit: `F/🏪️store/🏗️initialization/🔁️replay/🧬️native/🦀️.rs` reads `owners.operation_wire.original_receiving`.
- Root cause: the app surface installs the persisted operation wire (receiving, conflict target, batch digest) only in `ArtifactApp::persisted_document_store_owners`. `AppDocumentStoreOwnerProducer` used it. `EditorDocumentStoreOwnerProducer` and `ViewerDocumentStoreOwnerProducer` called `A::build_document_store_owners` directly. bim's `build_document_store_owners` returns the cold replay catalog, whose wire has a target (cycle 66 fix) but no receiving. The replay of a superseded operation therefore had no receiving capability.
- Fix (framework): both producers now call `<EditorApp<A> as ArtifactApp>::persisted_document_store_owners` / `<ViewerApp<A> as ArtifactApp>::persisted_document_store_owners`, the same catalog every live store gets.
- Verification: run 8 (gestures crate only) compiled with the fix. The v1 crate (history tests) has not been run yet: both crates together were repeatedly cancelled by the memory warden (exit 143) and by tooling faults, so v1 is still to run.

## 2. setView / engagementInput stall (located, not fixed)

Evidence (run 8, log in the session scratchpad, probe lines printed from the failing test):
`edit.idle stage=Edit demand=RetirementDemand{copy_bytes:194,depth:2} grant={items:1,copy:1048576,capacity:16777216,depth:4096}` repeated every call (counter 0 .. 4096).
- The presence preparation (`F/🔌️plugin/🫧️transient/🧵️publication/🧬️native`, phase 4) reaches `NativeSemanticPreparation` stage `Edit` after ~263 / ~401 productive units and then every `advance_edit` returns `SemanticEditStep::Progress(default)`.
- The grant is ample (copy 1 MiB, depth 4096), so it is not a grant or quote shortage of the native preparation. The idle answer comes from `MutationApplyEdit::advance` (`F/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs`), which has many idle `return Ok(Progress(default))` exits (`retained_mutation_demand_fits`, `once(...)` returning `None` when no effect opens, `Plan` stage `begin_retained_diff`). Which inner `Stage` it sits in was the open question; run 9 to 14 were meant to answer it with the wrapper probe `advance` -> `advance_impl`.
- Earlier rounds (fix3, fix4) already removed the 1<<20 reservation stall, the birth-work refusal and the missing conflict target; this is the next phase of the same ladder.

Next steps:
1. Run `-p semio-s-artifact-bim-model-gestures-tests` once with the peers' `[PROBE ...]` lines (set-field, source-owner, native, post, drivers, mutation-apply) in the build and read the first inner stage that idles.
2. If it is `Plan`/`Source`/`Preflight` with `once(...)=None`: the work ceiling `g`/quote for a whole-root retained set-field mutation (`RetainedRootMutation` birth work is `size_of::<Self>()+1`, fix4) is below what the stage needs. Fix the quote at the owner (set-field leaf), do not raise `TYPED_OPERATION_STALL_FAULT_CEILING`.
3. After the fix, run both crates and the framework crates touched.

## 3. Classification of the 10 failures of run 14 (gestures crate)

- 1 = the original stall: `a_wall_is_typed_through_the_entry_field_of_the_mounted_window_and_escape_empties_the_field` (`engagementInput`, `[263,0,0]`), unchanged.
- 9 = new: `a_move_shows_the_preview...`, `switching_the_utility_cancels...`, `an_offset_previews...`, `escape_cancels_the_chain...`, `the_select_utility_selects...`, `a_wall_is_drawn_with_the_arrow_keys...`, `the_world_window_draws_with_the_ground_point_of_its_ray`, `two_clicks_of_the_wall_tool...`, `the_gesture_in_progress_shows_in_the_3d_window...`. All panic with `live original Store slot remains allocated` (`plugin/🌱️initialization/🌱️genesis/📦️store/🦀️.rs:19`: a deref of a store slot whose owner was released).
- Classification of the 9: peer edits, not mine. Run 8 contained all my edits (history wire in both producers, probes) and had 181 passed / 1 failed. Between run 8 and run 14 peers edited `mutation-apply` (05:58), `replay/native` (05:02) and added `[PROBE]` lines in set-field, source-owner, post and drivers. My only change in that window was the pure wrapper `advance` -> `advance_impl` (no behaviour) and the removal of my probes. My history change only affects replay-initialization catalogs, not a store deref after release. Not yet proven by a run: run 15 was killed externally (exit 137), run 16 is in flight.

## 4. Files touched

- `F/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs` (producer uses persisted catalog; keep)
- `F/🔌️plugin/📜️declaration/🪟️surface/👁️artifact-viewer-trait/🦀️.rs` (same; keep)
- `F/🏪️store/🔁️replay/🎮️operation/🧬️native/🦀️.rs` (my `trace_idle`/`stall_probe` helper and probes added, then removed; the peer's `[PROBE]` lines in this file are not mine)
- `F/🏪️store/🔁️replay/🎮️operation/🌱️derived/🦀️.rs` (my probes added; peers/cleanup reverted them, now clean)
- `F/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs`: `advance` split into a thin wrapper plus `advance_impl` (still present, with an unused `entered` binding; fold it back once the peers' probes in this file are gone)
- Ticket helpers: `lifecycle-stall-run.sh`, `lifecycle-stall-run1.sh`; this file. Build logs live in the session scratchpad, outside the repo.
- No `[DEBUG lifecycle-stall]` line of mine remains in the tree.

## 5. Test results

- Run 8: gestures-tests 181 passed, 1 failed (the stall). Run 14: 172 passed, 10 failed (see 3). v1 crate (history tests, two_plan_windows): not yet run after the fix.
- Infrastructure faults along the way (not code): warden SIGTERM (143), broker `parent-memory` refusal, snapshot livelock (exit 75), tooling errors (reset intent, workspace path escape).
