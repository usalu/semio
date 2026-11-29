# Close-cleanup admission and the owned-child law (2026-11-29)

Plain cargo `-j 2`, target `/Users/ueli/t/src-pt16` (deleted at the end), `RUST_MIN_STACK=128M`, one test per process (`pt16-*.sh` here; logs deleted). Builds only while no `wasm32-wasip2` build runs and memory is at least 30% free.

## Verdict on the open item: fixture-side, with evidence (no product stall)
The earlier diagnosis ("the worker-job admission of the close-cleanup session never completes") was wrong. Measured with temporary `[DEBUG]` counters (removed):
- The admission completes: `RefusedWorkerSource` walks `source -> authority -> ... -> retire_empty` in 31 `admit_pending_batch` turns, the worker session is born, and the close job then runs. The pump grant is huge (15.7 M items, 511 MB copy), so the 2-item retirement loan of `caller.json` is not involved either: it only funds the fixture caller's own retirement.
- What starves is the close ladder. The lifecycle tests ran `PluginRuntime::new` with an inline one-item mounted policy (`maximum_items: 1, 32 KiB copy, 256 KiB capacity`) as the close grant. `runtime_drain_maintenance_source` and `mounted_owner_close_step` run under `state.mounted_policy.close`, so one close-ladder unit is settled per job step, and each job step costs about 50 host turns (advance, queue checkpoint, publish outcome pages, acknowledge, retire, resume). The ladder needs 3,834 unit steps (`Begin` ... `OwnedStores` ... `CancellationIssuer` ... `FinalBackings` ... `Uncovered`, measured under the documented grant): about 190,000 host turns under one item, against a 16,384-turn test bound. It always makes progress (every outcome carries a real receipt) and terminates, so the product is correct under any funded grant; it is just not finishable inside the bound.
- Documented minimum: `MountedOwnerPolicyV1::INTERACTIVE_COMPONENT` (`🏇️mounted-owner/🦀️.rs`, "64 one-item units batched within the turn, 16 MiB capacity ... covering power-of-two copy of the largest indivisible step"), the policy every hub composition and `fixture_mounted_policy()` already use. Under it `reactor_native_lifecycle_retains_exact_close_until_ack` retires in 28 s (3,834 ladder steps, items per step 12 to 64).

Fix (test side): `reactor_native_lifecycle_policy()` in `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-x/🦀️.rs` returns `INTERACTIVE_COMPONENT`; every native-lifecycle test that built the inline one-item policy (part-6-x 7 sites, part-6 command-ingress-pages 3, part-5 ingress 1) uses it. New law `reactor_native_close_cleanup_admits_its_worker_under_the_documented_close_grant` asserts the policy is `INTERACTIVE_COMPONENT`, asserts `close.maximum_items >= 64` (the cited minimum), asserts the close-cleanup worker session exists within 256 host turns of the close, and that Retired plus the final ACK release the owner inside the lifecycle bound.

## Owned-child law "original source loan refused foreign or closing caller context" (two product bugs, fixed)
`direct_owned_child_dispatch_retains_original_output_when_authority_capture_refuses` (unregistered verb, mount refused at phase 3):
1. `OriginalEmissionCapture::validate` (`👷️job/📨️emission/🎟️capture/🦀️.rs`) always called `caller.validate_context`, which refuses once the loan is `closing`. The first paid close step sets `closing`, the next step's own `validate` then refused it. While the capture itself is closing it now validates the caller with `validate_retirement_context` (the closing variant that checks the same issuer roots and clock).
2. The refused admission kept its operation's `typed_operation_reservations` slot (made at phase 1 by `admit_original_tool_lease`, released only at publication phase 7), so the close stopped at `Uncovered` ("plugin close retains an original frontier without its granted owner authority"). The typed-operation close (`close_typed_operation_granted`, `🪜️maintenance-ladder/📥️staging/🔒️close-ladder/🦀️.rs`) now releases that exact reservation (`release_reserved_emit_slot`) when it drops the terminal-empty admission. A mounted success path already released it, and the call only clears the slot when it still holds this operation id.
The law passes (both iterations); it is the focused test for both fixes.

## Counts
| Crate | Start of this task | Final |
|---|---|---|
| semio-plugin-tests-09-2 | 69 / 73 | 71 / 73 pass |
| semio-plugin-tests-11-2 | 27 / 40 | 33 / 41 pass (41 with the new law) |

Newly passing in 11-2: `reactor_native_lifecycle_retains_exact_close_until_ack`, `reactor_native_lifecycle_output_failure_...`, `reactor_output_fault_...`, `a_settled_reactor_turn_...`, `an_abandoned_ingress_owner_...`, the new admission law. Newly passing in 09-2: `a_long_command_stream_never_pins_the_retained_ingress_authority`, `direct_owned_child_dispatch_retains_original_output_when_authority_capture_refuses`.

## Product changes reaching sourcing wasm (all in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`)
1. `👷️job/📨️emission/🎟️capture/🦀️.rs`: `OriginalEmissionCapture::validate` closing-caller validation (any emission capture whose caller loan closes in more than one step).
2. `🪜️maintenance-ladder/📥️staging/🔒️close-ladder/🦀️.rs`: `close_typed_operation_granted` releases the refused admission's reserved publication slot.
3. Carried from the previous report: `🧵️instance/📥️staging/🔒️close-ladder/🦀️.rs` `close_rung_now` routing.
`⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs` and `⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🧯️cleanup-pumps/🦀️.rs` are unchanged except that this task's `[DEBUG]` lines and the earlier task's two leftover `[DEBUG]` prints in `runtime_close_cleanup_pump_one` are removed (behaviour identical).

## Files changed
Product: the two above. Tests: `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-x/🦀️.rs` (helper), `...part-6-x/🦀️.rs` (policy + new law), `...part-6/📥️command-ingress-pages/🦀️.rs`, `...part-5/🎡️maintenance-rotation-download-and-ingress/🦀️.rs`.

## Still failing
09-2 (2): `peer_presence_capture_...`, `peer_roster_saturation_...` (peer roster decode recipient, another agent's scope, diagnosis unchanged).
11-2 (8): `reactor_native_lifecycle_rejects_foreign_and_colliding_owners` and `reactor_native_open_preserves_the_neutral_actor_authority` (an open with an oversized or empty actor is not refused: `reactor_native_lifecycle_is_refused` returns false, an open-validation matter independent of the close ladder), `a_command_page_set_...` and `a_command_page_that_is_not_the_next_one_...` (they now pass the close and fail later: "actor inline return requires actual same-Source observation and controlled owner retirement", `🎭️actor/🎟️retained-turn/📦️return`, next to the ToolCancellationLeaseRetirement work of another agent), and the four unrelated ones `activated_tool_factory_keys...`, `shared_framework_actions...`, `reserved_undo_addressed_receiver...`, `every_mounted_surface...` (diagnoses unchanged).
