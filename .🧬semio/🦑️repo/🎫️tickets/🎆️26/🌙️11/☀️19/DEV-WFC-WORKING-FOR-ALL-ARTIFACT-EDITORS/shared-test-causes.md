# Causes of the first grid2d test failures, to check in all five editors (2026-12-22, 22:02)

Reported by the grid2d session after its first full run (321 passed, 27 failed). The fixes are in grid2d's files and not yet confirmed by a second run. R = `🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any`.

1. **Solve did not start.** `start_effect(window_id)` in `R/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs` passed only the tool id. It must pass the window too: `dsl_value!({ TOOL_RUN_ARG_TOOL_ID: TOOL_ID, TOOL_RUN_ARG_WINDOW_ID: window_id })`.
2. **"0 collapses in 2 ticks" is a mistake in the test.** A tick is staged in the step that solves and delivered by the next step. Count the growth since the previously delivered tick.
3. **Missing verb.** Every mutation kind needs: command variant, tool id (enum order), command id, publication route, dispatch arm, `command_from_action`, `action_describe`, a `CommandDefinition` and `action_args` (`R/✏️editor/🦀️.rs` and the grid window). App-level actions such as `commit-fill` live in `definition.actions`; the test helper must search there too.
4. **Failure reason from the host.** `🔨️modules/🏠️host/💡️inferences/🦀️.rs` must match the child's fault detail against all `WfcFailureKind::code()` values, not only `wfc-unsatisfiable`.
5. **SQLite column count.** `identity(doc,19)` must be 15 in grid2d, because `FloatRow` strips the IEEE companion columns (`R/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs`). Handled by the SQLite agent for all artifacts.
6. **Option labels.** Every enum in the mutation schemas needs `x-semio-ui.options {value:{en,de}}` (grid2d: change-tile-symmetry, create-tile, change-solver).
7. **Inference tests.** `AttemptsExhausted` needs a case with two decision levels (a tiny odd ring is correctly `Unsatisfiable`). A resume test must reuse the same `Operation`, otherwise the input is refused before the scope.
