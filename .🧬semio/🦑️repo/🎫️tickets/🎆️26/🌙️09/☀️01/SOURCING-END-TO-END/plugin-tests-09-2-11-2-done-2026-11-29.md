# semio-plugin-tests-09-2 and -11-2: done (2026-11-29)

Plain cargo `-j 2`, target `/Users/ueli/t/src-pt13` (deleted), `RUST_MIN_STACK=128M`, one test per process (`pt13-run.sh`, `pt13-gated.sh`, `pt13-retry.sh`, `pt13-some.sh`, `pt13-full.sh` in this folder; logs deleted). The gate only builds while no `wasm32-wasip2` cargo/rustc runs and `memory_pressure` is at least 30% free (it first matched a peer's idle wait shell by command text, fixed by anchoring on the toolchain binary).

## Counts
| Crate | Start of this task | Final |
|---|---|---|
| semio-plugin-tests-09-2 | 67 / 73 | 69 / 73 pass |
| semio-plugin-tests-11-2 | 26 / 40 | 27 / 40 pass |

## Priority 1: `a_refused_task_resume...` (fixed, test-side; no product stall)
Two independent causes, neither a product stall once the harness is right:
- The test built `VcsArtifactApp::new` and never settled the store constructor. `advance_typed_operation_publication` returns early while the constructor holds its receipt (`has_constructor_receipt`), and the host takes that receipt every turn but the law never did, so the queued follow-ups sat at `pending=true runnable=true` forever. It now calls `settle_store_constructor`.
- With the constructor settled, the "registry-less" app delivers a valid follow-up (it has a declared catalog), so "every follow-up is refused" was a stale premise. The real refusal is at the queue: bytes that decode into no typed command are refused by name (`interactive-job.task-resume-command`) in `queue_task_resume_command`. The law now queues valid, undecodable and valid follow-ups, asserts the named refusal and that both valid ones are answered in order (outcomes arrive through the settlement receipt's `resume_outcomes`). It passes.

## Priority 3: owned-child laws (2 of 3 fixed)
- `framework_reserved_emit_busy_completion_keeps_original_fixed_owner`: the `terminal_seen` / `user_cancel_requested` flips are gone; the mounted operation closes through the ordinary bounded close. Passes.
- `reserved_mounted_source_survives_denied_first_birth...`: no field flips; after the unfunded first step (identity and progress unchanged) the funded step must reach the worker candidate (stage `Worker` with a session or a rejected session), then the ordinary close. Passes.
- `direct_owned_child_dispatch_retains_original_output_when_authority_capture_refuses`: REAL PRODUCT FINDING, partly fixed. After a refused mount the admission (`tools.original_emission_admission`) still owns its cancellation lease alias, but `close_rung_now` only routed to `TypedOperations` from `RetainedFields`/`FinalBackings`/`Uncovered`, so the ladder sat on `CancellationSlots` forever (`cleanup_slot`: the issuer state `Arc` had a second owner). Fixed: `close_rung_now` now routes `ToolLeaseAdmission`, `DocumentWindowAdmission`, `CancellationSlots` and `CancellationIssuer` to `TypedOperations` while an emission admission, result, receipt or construction is retained. The stall is gone; the close now fails one step later with `original source loan refused foreign or closing caller context` (`OriginalCallerSourceLoan::validate_context` rejects the captured input's loan because `closing` is already set when the admission closes it). Open.

## Priority 2: native close ladder (open, diagnosis)
Not a missing executor step: `poll_kernel_turn` already runs `drive_turn_executors` (reactor and task executors) every turn, native and wasm alike; `pump_process_worker_pool` is a no-op natively because the native pool has threads. What the 10 lifecycle tests stall on is the runtime close cleanup pump (`runtime_close_cleanup_pump_one`): its `RefusedWorkerSource` admission stays `rejected=true, session=false` and walks `pp:ready|sa:advance|aa:prepared|as:origin_body|as:fault_admit|as:builder` forever (a 300000-turn bound was still not Retired after 65536 turns), so the worker-job admission of the close-cleanup session never completes under the fixture's per-turn authority (`caller.json`: `retirementLoan` 2 items, 32 KiB copy, 256 KiB capacity; the payload builder of the worker fault page makes one step per turn without ever finishing). The shared poll path is already one path; the missing piece is the grant/loan the host gives that retirement step (a host-shaped caller needs the host's real retirement loan, not the fixture's two-item one). Not changed.

## Priority 4: peer roster "native construction requires its original recipient" (open, diagnosis)
Product, not fixture: `PeerRosterPublication::step` (`👥️peer/🦀️.rs`) builds its own `NativeDecodeControl::new_retained` with no construction recipient and decodes through it, so the first roster with peers faults in production as well. Routing it through `cx.with_native_receiving_work` (the pattern of the time-travel `receive_step`) removes the fault but never runs: the maintenance step's loan is one item and the receiving scope needs more, so `with_native_receiving_work` answers `false` every turn. I tried it, measured it and reverted it; the product needs a decision on the maintenance grant of a roster step (or a receiving scope that draws from the effect). Not changed.

## Product changes reaching sourcing wasm
One: `🧵️instance/📥️staging/🔒️close-ladder/🦀️.rs` `close_rung_now` (the rung routing above). It changes behaviour only when an emission admission, result, receipt or construction is still retained during the late rungs, a state that previously never terminated. No other product crate changed (all temporary `[DEBUG]` lines of this task are removed; the `[DEBUG]` lines left in `⚛️reactor/🎟️context/🌉️call/...` and `cleanup-turns` line 118 belong to peers).

## Files changed (paths relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`)
- `🧵️instance/📥️staging/🔒️close-ladder/🦀️.rs` (product, above)
- `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-6/🧵️spawned-task-resume/🦀️.rs` (refused task resume law)
- `🧪️tests/🔬️plugin-runtime-plugin-builder-contract/📨️owned-child-dispatch/🪪️admission/🦀️.rs` (two laws without internal flips)

## Still failing
09-2 (4): `a_long_command_stream...` (lifecycle close), `direct_owned_child...refuses` (loan validation above), `peer_presence_capture...` and `peer_roster_saturation...` (roster decode recipient).
11-2 (13): the 8 lifecycle-class tests (`reactor_native_lifecycle_retains_exact_close_until_ack`, `..._output_failure_...`, `reactor_output_fault_...`, `a_settled_reactor_turn_...`, `an_abandoned_ingress_owner_...`, `a_command_page_set_...`, `a_command_page_that_is_not_the_next_one_...`, plus `reactor_native_lifecycle_rejects_foreign_...` and `reactor_native_open_preserves_...`), and the 4 unrelated to the close ladder: `activated_tool_factory_keys...`, `shared_framework_actions...`, `reserved_undo_addressed_receiver...`, `every_mounted_surface...` (diagnoses unchanged from the 2026-11-28 report).
