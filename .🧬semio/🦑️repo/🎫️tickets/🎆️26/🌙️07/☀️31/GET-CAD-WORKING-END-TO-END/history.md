# History agent: history_convergence failures

## Status
Source fixes made; verification run (`sh suites-run.sh history_convergence`, PID 25650, output generated/hist-run1.out) was still queued in the admit scheduler (position 16) when this report was written. NOT RUN, NOT PASSED. Another agent's identical run (PID 16216) is also queued.

## Root causes
1. `context::quick::history_edits_end_to_end` ("none of the 0 committed and 0 derived editable cases"): the fixture crate moved to `editor/tests/fixture/history/packages/rust`, but `fixtures()` still joined `../../../../..`, which resolves to `✏️editor`, not the subset root `✳️any` that holds `🧪️tests/🧫️fixtures` (the mutation fixtures). Harness bug. Fixed to `../../../../../..`.
2. `context::child_history_edits_end_to_end` ("hydration retains its complete unreceived original failure"): the close refusal is secondary. The child scenario's seed (`translateSelection`) or the archive reload failed first; the harness then closed the failed app with `acceptance_close`, which panicked on the retained hydration failure and hid the real reason. Same family as the qualify agent's translate_selection / inspector failures (child-edit routes), so the primary failure belongs there. Harness now reports the real reason: new `acceptance_close_after` (reason + pump result + close refusal) used in `acceptance_child_seeded` and `acceptance_reloaded` error paths.

## Files
- ✏️s/.../✳️any/✏️editor/🧪️tests/🧰️fixture/⏪️history/🦀️.rs (fixtures root)
- 🧰️framework/.../🧪️tests/🧪️history-edit-acceptance/🎛️acceptance-policy-pump-and-drive/🦀️.rs (acceptance_close_after)
- 🧰️framework/.../🧪️tests/🧪️history-edit-acceptance/💾️reload-and-child-history-scenarios/🦀️.rs (use it)

## Open
Child test still red until the run shows the primary seed failure and the child-edit route is fixed (qualify agent).

## Added: commands_lanes `every_example_load_is_admitted_and_settles...` (forest-left: no terminal page)
Instrumented the loop in `🔬️unit/🧰️command-fixtures-and-retained-lanes/🦀️.rs` with a TEMPORARY `[DEBUG]` eprintln (turn count, pending flag, last page lanes) to tell a loop-budget exhaustion (100k turns) from an early exit without terminal page. Run `sh $T/suites-run.sh commands_lanes` (output generated/hist-lanes1.out) queued; NOT RUN yet. The [DEBUG] line must be removed after the cause is fixed.

## Update 22:25 (run history_convergence 22:22 = 10/16)
Classification from the full panics (not the peer's [CLOSEDIAG]/[PROBE]/[TTTALLY] noise):
- `quick::history_edits_end_to_end`: MINE FIXED. Cases are found now (the "0 committed" refusal is gone). It now fails at pump (`pump-and-drive:124`) with `value.refusal ownershipLimit: funded final payload extent cannot extend or reallocate` (source: framework value list reservation `🌱️value/📋️list`), raised while the replay runs: the peer's in-flight store-replay close rework (ReplayOwnedState, NativeSemanticPreparation::into_retirement probes). Same exact fault for `documents_reload_identically` and `quick::conflict_history_edits_end_to_end` (both passed 15:48, regressed with the peer change). Not mine; rerun once the peer's probes are gone.
- `child_history_edits_end_to_end`: harness now shows the primary: "the archive load did not settle" then the retained hydration failure. The archive load fails first (reload of the child-seeded document), probably the same replay/owner regression; the seed itself (translateSelection) passed this time. Rerun after the peer's change.
- `translate_selection...`, `an_inspector_edit...`: qualify agent.
- history_forest: 21:56 exit 0 (green).
- Build break `acceptance_close_after` not imported: fixed (import added in crate root); hist-check still queued, but later suite builds compiled it.

## commands_lanes example load (forest-left)
20:46 run with my [DEBUG]: `turns 99999 pending true lanes [] loaded false`: not a budget overrun at the end, the operation produces NO page and no LoadDocument in 100000 turns, i.e. the retained setActiveExample job never advances (handler itself is trivial: forest_play_scene OnceLock + encode_pack of a ~1-node parent). Added `typed_operation_diagnostic()` to the [DEBUG] line (unit test file `🔬️unit/🧰️command-fixtures-and-retained-lanes/🦀️.rs`) to name the stuck owner; the next commands_lanes run (chain B / queued 21913) will print it. [DEBUG] must be removed after the cause is fixed. NOT root-caused yet.

## Added: import_media `cad_intrinsic_geometry_media_preserves_actual_file_owner` (DepthLimit "typed child birth exceeds admitted parent depth")
Root cause (read, framework off-by-one): `TypedChildEmitPreparation::retire_one` (📜️declaration/📨️emission/🛬️lifted/📦️preparation/🦀️.rs) admits the pending owned mutation with `admit(.., &mut effect.nested(child))` where `child.maximum_depth = grant.maximum_depth - 1`, but `retire_demands` quoted the builtin birth demand (`artifact_retirement_owned_birth_demands`, whose depth already is controlled depth + 1 for the admit's own nesting) WITHOUT the nesting of `retire_one`. A grant sized exactly to the quote therefore reaches `artifact_retirement_admit_owned` one level short: `grant.maximum_depth < demand.depth` -> DepthLimit. (The factory path quotes depth 2 for the same nesting; the builtin path was inconsistent.) Fix: the builtin quote adds one level (checked). Not run: waits for the next import_media run (import agent's queue, no duplicate queued). Other quote consumers get the larger depth automatically; a test asserting the old exact depth would need updating.

## commands_lanes example-load stall: ROOT CAUSE = test harness (fixed, unrun)
Diag `rej=true/true` is NOT a refusal: `session_rejected` is the `RefusedWorkerSource` that holds the worker job while its session admission is `pending` (full-operation `Worker` stage -> `admit_pending`). `admit_pending` returns Ok(false) forever whenever `cx.should_yield()` or the grant is empty (`prepare_pending_params`/`acknowledge_admission`). The test loop drove `maintenance_step`/`advance_typed_operation_publication` on one `scope.cx()` WITHOUT `fixture_renew_turn` (renewing the fuel/grant per turn, which `settle_registered_typed_operation_within` does every turn), so after the first turns the caller context was spent and admission idled for 99,999 turns with no page. Product is right. Fix: the test now settles with `semio_plugin::artifact_app_laws::settle_registered_typed_operation` (the host's exact bounded continuation + ACK protocol) and asserts on its receipt (no Fault lane, Terminal lane, exactly one LoadDocument effect). [DEBUG] print removed with the old loop. Needs the next commands_lanes run.

## Presence-close / factory-proofs / translate (commands_lanes 23:15)
Not caused by my +1 depth change (it only changes the quote of a typed child preparation's builtin-owner retirement; those tests allocate nothing there) and not by CAD: panic `job/⏱️context/🧪️testing/🎟️caller/🦀️.rs:182` receipt vs observed heap; assigned to a dedicated agent per the coordinator. Pinned numbers untouched.
