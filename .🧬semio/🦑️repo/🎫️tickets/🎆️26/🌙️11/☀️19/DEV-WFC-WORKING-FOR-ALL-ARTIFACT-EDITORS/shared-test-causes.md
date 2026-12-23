# Causes of the first grid2d test failures, to check in all five editors (2026-12-22, 22:02)

Reported by the grid2d session after its first full run (321 passed, 27 failed). The fixes are in grid2d's files and not yet confirmed by a second run. R = `🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any`.

1. **Solve did not start.** `start_effect(window_id)` in `R/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs` passed only the tool id. It must pass the window too: `dsl_value!({ TOOL_RUN_ARG_TOOL_ID: TOOL_ID, TOOL_RUN_ARG_WINDOW_ID: window_id })`.
2. **"0 collapses in 2 ticks" is a mistake in the test.** A tick is staged in the step that solves and delivered by the next step. Count the growth since the previously delivered tick.
3. **Missing verb.** Every mutation kind needs: command variant, tool id (enum order), command id, publication route, dispatch arm, `command_from_action`, `action_describe`, a `CommandDefinition` and `action_args` (`R/✏️editor/🦀️.rs` and the grid window). App-level actions such as `commit-fill` live in `definition.actions`; the test helper must search there too.
4. **Failure reason from the host.** `🔨️modules/🏠️host/💡️inferences/🦀️.rs` must match the child's fault detail against all `WfcFailureKind::code()` values, not only `wfc-unsatisfiable`.
5. **SQLite column count.** `identity(doc,19)` must be 15 in grid2d, because `FloatRow` strips the IEEE companion columns (`R/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs`). Handled by the SQLite agent for all artifacts.
6. **Option labels.** Every enum in the mutation schemas needs `x-semio-ui.options {value:{en,de}}` (grid2d: change-tile-symmetry, create-tile, change-solver).
7. **Inference tests.** `AttemptsExhausted` needs a case with two decision levels (a tiny odd ring is correctly `Unsatisfiable`). A resume test must reuse the same `Operation`, otherwise the input is refused before the scope.

## 23 December, 08:30: first full run of wfc3d (461 passed, 13 failed)

- Shared candidate: receiving a packed string longer than one copy grant makes no progress (`check_receiving_round_trip`). The store agent investigates.
- The other twelve are wfc3d's own: graph window identity and scene, viewer pins, editor actions and handlers, inspection panel, preview selection view. The 3D agent fixes them in one go.
- Watch for the same groups in the other editors: every declared action has a handler; selection offers every batch action; live preview after the faster engine.

## grid2d's first full run (08:30): eleven failures, all fixed

- Real fault: cancelling a solve that was still compiling its model did nothing; it now ends the run. Every editor checks this case.
- Real fault: history editing offered an omitted default value (symmetry) as a change and then refused it.
- The rest were outdated or wrong tests, with reasons in `grid2d-production.md`.

## bitmap's first full run after the switch (09:04): 427 passed, 3 failed, all fixed

- Real fault, not fixed yet: 2,003 instead of at most 48 round trips for one solve through the service (engine agent). The other editors have no test for it yet (see `inference-switch.md`).
- Two tests expected a checkpoint that the faster engine no longer reaches on a small example.

## wfc2d's first full run (09:20): 433 passed, 26 failed, all fixed

- Real fault: `nodeGraphEdit` was declared as a command, so dragging and wiring would have been refused in the running editor. wfc3d declares it as an action (checked).
- Real fault: a live fill that reached the backtrack or attempt limit lost the slots it had decided. wfc3d has a passing test (`a_run_out_of_backtracks_keeps_its_partial_result`). grid2d, grid3d and bitmap have none for the live fill: each adds one.
- Real fault: the live preview laid the trace over the assignments; now as in wfc3d.
- Real fault: cancel during compilation, as in the other editors.
- Test side: tests mounted in the wrong crate, stale expectations, an unreleased UI tree.
