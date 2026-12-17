# s3d-gate report (lane s3d-gate)

## Result
Law `one_mutation_publishes_in_a_bounded_size_independent_number_of_host_turns` (crate `semio-s-artifact-puzzle-3d-editor`, target `editor-gestures`) PASSES: translate and delete now take 8 ladder turns on the 1-object and the 180-object scene (before: 9 and 9). The 64-item grant is untouched.

## Why each early turn ended (measured, temporary tracing, removed)
Per-pump traces printed items spent per turn, the pump's own wait cause and the unit loop's break conditions.

Translate, small scene (items are `copied_items` of the turn grant, 64 per turn):

| turn | units | items | ends because |
|---|---|---|---|
| 1 | 12 latestWins | 12 | dispatch mounts the operation; loop in `advance_typed_operation_publication_turn` (`...📬️publication/🔁️stall-witness-and-unit-advance/🦀️.rs`) breaks on `latest_wins_order.front() != selected` (the command left the order) and on `!tool_operations.is_empty()` before the operation's first worker unit could run |
| 2-17 | 1 worker each | - | worker receipts (not counted on the ladder) |
| 18 | 12 (store) | 56 | item-bound: the Artifact lane chain (`store_unit_run`, `📬️typed-operation-unit/🦀️.rs`) is funded `grant - 10` scope headroom = 54 and stops at `prior_items >= body.maximum_items`; the remaining 8 items are below `original_receiving_scope_headroom` (10) + 1, so the pump hands the turn back (`publication_turn_funds_step`, `🏃️mounted-run-and-pump/🦀️.rs`, wait cause "the turn phase items cannot fund one receiving step", have=[8,0,..]) |
| 19 | 1 (one 56-item chain) | 56 | same item bound (54 funded + 2 leftover steps) |
| 20 | 8 | 18 | stage became `AwaitingAck`: the result page was queued (`queue_page`, `🧵️retained-command/🔄️full-operation/🦀️.rs`), the pump returns on `stage != Publishing` and the host must acknowledge the page |
| 21 | 64 | 64 | item-bound (10 page-retire items plus 54 lane items) |
| 22 | 29 | 29 | `AwaitingAck` again (second page) |
| 23 | 43 | 43 | `AwaitingAck` (third page) |
| 24-25 | 1 each | - | retirement |

So the early "12, 1, 7 unit" Store turns were not unit-bound: units are not items. Turn 18 spends 56 items in 12 units, turn 19 spends 56 items in one chained unit. They are item-bound by the receiving scope headroom, not by a gate, a lease, a clock or a yield rule. `blocked_here` in the Store bundle never fires on this path (no `BLOCKED` result in the chain trace); the `PreflightingCommit` gate is not what ends the turns.

Why no further merge is legitimate: the first publication segment costs 130 items (56 + 56 + 18), more than two turns' grant (2 x 64 = 128) even with zero stranding; the later page segments are separated by `AwaitingAck`, a host round trip. The worker-to-publication handoff (turn 17 to 18) is held by the pending worker ownership receipt (`publication_ownership_progress`, run guard in `publish_mounted_typed_operation_run_admitted`), a single receipt per exchange.

## Fix (the legitimate same-turn continuation)
The dispatch turn (turn 1) stopped as soon as the command mounted its operation, so the operation's first worker unit was deferred to a separate host turn. Worker turns are exempt on the ladder, so merging them is exactly the "ready but deferred" class. `advance_typed_operation_publication_turn` now keeps the turn open when the next advanceable operation is in the `Worker` stage and holds no pending receipt (`publication_turn_admits_next`): the dispatch turn carries the first worker unit, and a second worker unit (which would need a second receipt) is still refused. One host turn less, with the same worker unit count, so the ladder (turns minus worker units) drops from 9 to 8.

Changed file:
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🔁️stall-witness-and-unit-advance/🦀️.rs`: new pure helper `publication_turn_admits_next` (docstring, unit test `a_dispatch_turn_that_mounted_its_operation_also_runs_the_first_worker_unit_but_no_second_receipt`), used by the loop break condition (replaces the separate `!tool_operations.is_empty()` and `front != selected` breaks).

The law itself was the failing test first (9 vs 8, logs `🗑️generated/s3d-gate/g4.log`, `g5.log`), and passes with the change (`g7.log`).

## Tests run
- Law: passed (g7.log).
- Regression runs of the plugin crate lib filter `publication` and the whole `editor-gestures` target: see the bottom of this file.
- Store bundle tests: the Store bundle crate was not edited by this lane (all measurements show it does not end the early turns), so they were not re-run.

## Tracing
All `S3DGATE` tracing (pump, unit, store run, loop) was removed; `grep S3DGATE` over the framework is empty.

## Helper
`s3d-gate-run.sh` in the ticket root is `native-tests.sh` without `--locked` (the 3D `Cargo.lock` is stale).

## Regression results
- `semio-plugin-instance-typed-ops` lib, filter `publication`: 10 passed (includes the new helper test and `selected_publication_streaks_match_the_fixture`).
- `semio-s-artifact-puzzle-3d-editor` test target `editor-gestures`: 51 passed, 0 failed (includes the law).
