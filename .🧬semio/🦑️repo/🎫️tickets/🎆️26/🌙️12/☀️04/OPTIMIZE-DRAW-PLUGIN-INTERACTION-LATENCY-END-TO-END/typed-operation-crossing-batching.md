# Typed Operation Crossing Batching (2026-12-04)

## Findings (read from code, corrected against the task premise)
- The reactor already batches inside one host turn: `drive_typed_operation_worker` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs:55`) loops `drive_worker_step` up to `INTERACTIVE_TURN_WORKER_PUMPS` (256), 4 ms wall, the policy's 64 items, and stops on zero progress or yield. `drive_worker_step` (`retained-command/🔄️full-operation/🦀️.rs:~564`) lends `min(fuel, max_work_units_per_step)` to ONE `pump_one_for_interactive_turn`. That is the real per-pump bound: the loan refuses overspend.
- The worker steps inline on the original caller (`try_step_on_original_caller`), so no pool crossing is involved.
- Real convoy 1 (driver): one job step costs four lifecycle steps (pump, semantic, outcome acknowledgement, resume). The driver classified `worker_outcome_pending` as Close family while pump and semantic are Preparation family. A turn may carry one receipt family only (`collect_original_receipts`, "at most one pending receipt family"), so every job step forced a family switch and a break: about two host turns per job step.
- Real convoy 2 (draw): the gesture job returned `Yield` after each wire page and after validation because its contract allowed one unit per step, so a gesture cost pages + validate + dispatch job steps.
- Bounded commands (`bounded-commands:102`) use `bounded_first_step(..., 1 unit)`: one dispatch is the unit and one first step. That is a real bound, left as is; it benefits from convoy 1.

## Changes
1. `retained-command/🔄️full-operation/🦀️.rs` (before `worker_retirement_pending`): new `worker_step_is_closing(cancelled, preparation)`. Cancellation, terminal, user cancel, producer retirement and refused admission stay Close. A non-terminal outcome acknowledgement stays in the Preparation family when its quoted demand fits the preparation grant (`retained_clone_grant_admits`), otherwise Close.
2. `.../👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs` (`drive_typed_operation_worker`): uses it with the remaining turn grant, so pump, semantic, ack and resume run back to back in one turn. Receipts are still summed into exactly one family receipt; accounting is unchanged.
3. Draw `✳️any/✏️editor/⚙️gesture-jobs/🦀️.rs`: `turn` loops over page feed, validate and dispatch while fuel remains and `should_yield()` is false; it yields only when the loan is spent or geometry is not ready. `DRAWING_GESTURE_UNITS_PER_STEP = RAW_BYTES / TOOL_WIRE_PAGE_BYTES + 3` (2 pages, validate, dispatch, completion = 5) replaces the 1-unit contract value; each unit is still charged exactly.
4. Snapshot clones (`🖐️gesture-owners/🦀️.rs:161,259`): `original.snapshot` is `Arc<DrawingSnapshot>` and `DrawingToolBase.document` is `Arc<DrawingSnapshot>`; the clones are refcount bumps, and the snapshot itself is persistent (`PagedList`). `TracePointerJob::new` copies only the id. No change needed.

## Tests
- `gesture-jobs/🧪️tests/🦀️.rs`: `drawing_gesture_feeds_every_page_and_validates_in_one_step` (2 pages plus validation in one step), `drawing_gesture_cancelled_step_feeds_no_page`; existing one-page test now loans exactly 1 unit.
- `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🎟️typed-operation-slots/🦀️.rs`: `a_batching_turn_grant_drives_a_typed_operation_in_far_fewer_host_crossings_than_a_one_item_grant`, driven by `test_typed_operation_batches_worker_steps_into_few_crossings` in the `wp3-owners` retained-command test host (receipts retained and checked per continuation by the harness).

## Results
Not verified by a green test run.
- Draw gate run (`repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-draw-drawing-editor --lib gesture`, workspace `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing`) queued about 15 min on `door.capacity`, then was refused before the compiler: `Rust crate semio-plugin-instance-app exceeds its source boundary: 16 of 32 files, 263547 of 262144 bytes`. Other agents edit that crate concurrently (root-read, maintenance-ladder, plugin-app-impl); my edit there is +45 bytes on one line. Needs a split of that crate by whoever owns it.
- SDK gate run (`-p semio-plugin-tests-16 batching_turn_grant`, root workspace): the library crates and the new test host function compiled; the `tests-16` lib test failed with 98 pre-existing errors in other `part-3` modules (e.g. `close_child_one` missing on `Emit`), none in the typed-operation-slots file or in my edits. The new crossing test therefore did not execute; its threshold (`many * 2 <= one`) is unmeasured.
- Plain `cargo` is refused by repo policy (`Original compiler ingress requires the repository launcher`), so no fallback was possible.

## Verification update (2026-12-05)
- Draw editor `gesture_jobs` tests: 4 passed, 0 failed (`draw-gesture13`). Test fixes: the wire input is sealed before feeding (`RetainedToolWireInput::seal`), cancellation goes through `caller.cancel().cancel_now()`, and every fixture caller ends with `retire_exact()`.
- Proof-catalog contract drift fixed: `DRAWING_GESTURE_CONTRACT` (`✏️editor/⚙️gesture-jobs/🦀️.rs`) is the single contract shared by `DrawingGestureOperationJobFactory::execution_contract` and the `🔏️proof-catalogs` gesture row. The stale literal there (1 unit per step) made the catalog-authority join reject the editor at boot.
- Draw viewer 16/16 and draw write (export) 16/16 pass (`draw-crates12`).
