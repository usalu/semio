# Reactor fix 2 and 5 (2026-12-12)

Status: code written, NOT yet compiled or run. Every `repo cargo test` attempt was refused with exit 75: the shared rust cache image `.cache/b/r/m` stayed below the 8 GiB gate (0.1 GiB free after two `repo cache gc --area=rust` runs while other agents fill it). Re-run when the image has room.

## Changes (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/...`)

- `🔄️turn/🔌️extension-invocation-and-command-ingress/🦀️.rs`: new `ParkGate` (a ring that completed `2*occupied` consecutive no-movement steps parks at the current input epoch; woken by the next epoch). `EXTENSION_INVOCATION_GATE`, `retained_extension_invocation_runnable(epoch)`. `advance_retained_extension_invocation(epoch, cx)` skips while parked, does not record when it could not run (yield, empty grant), and records movement as ledger (fuel, retained progress), owner shape or emitted effect.
- `🔄️turn/📥️receiving/🦀️.rs`: same gate for the reply owners (`RESPONSE_GATE`, `response_runnable(epoch)`, `RetainedResponse::shape`); `advance_responses` skips while parked.
- `🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs` (`settle_turn_work`): `extension_invocation` source = `retained_extension_invocation_runnable || response_runnable || intent_pending || forms::pending` (parked rings report Idle). Wake: the existing `runtime.typed_input_epoch` (events, commands, any turn progress, wake from idle), so no wake can be lost; the host re-polls only on an event/timer, which is a wake from idle.
- `🔄️turn/📨️event-dispatch/🦀️.rs`, receiving `retain_completed`: a new owner resets its gate.
- `🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs` (fix 5): a funded unit that published nothing and left the ledger (retained, reserved, fuel) unchanged now parks even when it never called `note_awaiting_input`, after `TYPED_OPERATION_UNMOVED_PARK_STREAK=4096` units (still 64 when it declared awaiting). No `consume_fuel(1)` was added. Units that spend (flowEvalResolve fold work) are not quiet and are untouched. Not done: the retained-command-job already notes awaiting for a no-progress `work.step`; its remaining `consume_fuel(1)` calls follow real receive progress or a grant shortfall and were left.

Not covered: `intent_pending` and `forms::pending` still report more-work unconditionally (field spin source not yet proven to be them).

## Laws

- `🔄️turn/🧪️tests/🅿️parked-owners/🦀️.rs::a_parked_extension_invocation_yields_zero_more_work_turns_until_an_input_arrives` (crate `semio-plugin-reactor-turn`, filter `parked_owner`): 1 000 polls at a parked epoch = 0 runnable, next epoch wakes, movement clears.
- `🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🛂️continuation-publication-and-host-crossing/🦀️.rs::a_zero_progress_typed_operation_parks_and_resumes_within_one_turn_of_its_input`: unacknowledged result pages, 512 turns, no poll and no runnable scan after the park, resumes within 16 turns after ack plus `note_input`. Its thresholds are unverified until run.

## Results (2026-12-13)

Every run wrapped in `repo capacity run --memory=2100 --`. Repeated ENOSPC on the 30 GiB rust image: `repo cache gc --area=rust --reclaim=8GiB` freed nothing, `--budget=16GiB..20GiB --reclaim=8GiB` freed 8 GiB each time (other agents refill it within minutes). Memory refusals retried after 60 s. The coordinator then put all cargo runs on hold (component rebuild needs the disk; future runs need `CARGO_INCREMENTAL=0`), so steps marked UNVERIFIED have not run.

1. `repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-reactor-turn`: PASS, 18 passed 0 failed, including `parked_owner_laws::a_parked_extension_invocation_yields_zero_more_work_turns_until_an_input_arrives`.
2. `-p semio-plugin-tests-16 plugin_builder_contract_tests_3` (filter `zero_progress_typed_operation`): the filter ORs with the module name, so the whole module ran: 19 passed, 24 failed, 1 filtered. The target law and its sibling `a_parked_typed_operation_costs_no_poll...` pass every assertion of their own bodies and then fail only in `OriginalFixtureCaller::retire` ("caller retirement exceeded its supplied turn bound"). A parking-off rerun (`TYPED_OPERATION_UNMOVED_PARK_STREAK=u32::MAX`) gave the identical 19/24 split, so the parking fix does not cause the 24 failures (22 belong to the other agent's G1-G7 list). The constant is back at `4_096`.
   - Root cause of the retirement failure (diagnosed from prints, now removed): the destroyed app's close pump stayed `Ready` for 100 000 steps with its refused-worker admission pending in phase `authority`, spending no fuel (1 999 842 left). The laws' close loops step `plugin_step_close_cleanup` on one lent turn and never renew it; the working harnesses (`live-cleanup-zero-progress-law`, `folder-reload-route`) call `fixture_renew_turn(cx, turn_fuel, grant)` before every step. The app therefore never closes, keeps the caller's return rows, and the caller cannot retire. The child-member close (`ChildMemberRetirement::close_step`, the coordinator's G7 suspect) was not involved: none of its three instrumented zero-progress paths fired.
   - Fix (UNVERIFIED, not run): `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🛂️continuation-publication-and-host-crossing/🦀️.rs` gets `retire_destroyed_app` (renews the turn each step) replacing the five close loops, and `settle_typed_operations` (drives and acknowledges pages until nothing is runnable) before both parking laws drop their app. Both laws keep `CompositeEdit`; their maintenance and close shares use `INTERACTIVE_COMPONENT` while preparation stays 1 item so the result page is still held. The same stale loop exists at `📍️retained-operation-close-and-checkpoint` line ~111; handed to the other agent.
3. Extension-continuation tests (`⚛️reactor/🧪️tests/🔬️extension-continuation`, mounted as `extension_continuation_tests` in `semio-plugin-tests-03-2` via `🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⚛️reactor-core/🧱️unit-1`): NOT RUN, blocked by the cargo hold. Command to run: `repo capacity run --memory=2100 -- env CARGO_INCREMENTAL=0 repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-tests-03-2 -- extension_continuation_tests`.

To verify after the hold: rerun step 2 for `-- a_zero_progress_typed_operation a_parked_typed_operation_costs`, then the whole module, then step 3.

### Re-run after the cargo hold lifted (2026-12-14)

Steps 1 to 3 did not run. Six attempts of step 1 (`env CARGO_INCREMENTAL=0 repo cargo ... test -p semio-plugin-tests-16 -- a_zero_progress_typed_operation a_parked_typed_operation_costs`) all ended with exit 3 (`NOT RUN (capacity)`), no code judged. Cause is deterministic, not transient: after lane d was cleared the cache is cold and the compiler unit `semio_plugin_tests_05_4` needs about 2581 MiB, above the 2100 MiB grant (`[parent-memory] compiler needs an estimated 2581 MiB but its parent memory grant allows 2100 MiB; retry with a larger active grant`). Waiting does not help. The host had about 7.3 GB available (2 GB spare) at that time, so `--memory=2700` would be admitted. That is above the 2100 MB cap set for this task, so it needs approval before use.

Next step once approved: `repo capacity run --memory=2700 -- env CARGO_INCREMENTAL=0 repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-tests-16 -- a_zero_progress_typed_operation a_parked_typed_operation_costs`, then the whole module, then `-p semio-plugin-tests-03-2 -- extension_continuation_tests`.

### Re-run with `--memory=2700` (2026-12-14)

Step 1 again did not run: six attempts, all exit 3 (`NOT RUN (capacity)`), no code judged. Each attempt queued 15 minutes for grant growth and was then refused: `semio_plugin_tests_16` itself now compiles as a unit that needs about 3885 MiB (`[parent-memory] compiler needs an estimated 3885 MiB but its parent memory grant allows 2700 MiB`; the earlier unit `semio_plugin_tests_05_4` needed 2581 MiB). The coordinator capped the grant at 2700, so I stopped. Host at that time: 7.3 GB available, 78 MB spare above the floor, a wasm rebuild holding a 3500 MB grant.

Needed to continue (decision for the coordinator): either a grant of at least about 3900 MB for the three steps, run after the wasm rebuild frees memory, or a fleet worker (`repo fleet`, suggested by the scheduler). Steps 1 to 3 are otherwise unchanged and still pending; my test-file helpers (`retire_destroyed_app`, `settle_typed_operations`) remain uncompiled.

### Results with `--memory=3900`, `CARGO_INCREMENTAL=0` (2026-12-14)

1. Two parking laws (`-p semio-plugin-tests-16 -- a_zero_progress_typed_operation a_parked_typed_operation_costs`): 0 passed, 2 failed in 0.08 s. Both now fail in my `retire_destroyed_app` helper: renewing the turn lets the close pump run, and it faults `plugin.internal.zero-progress` ("cleanup pump made no progress for its whole stall credit", last reading "zero-progress receipt ... app GrantedMounted"), with `[TRACE] typed-operation slots live=1/64`. The close cannot finish while the CompositeEdit typed operation's slot stays live; that is the same slot-leak signature as the other agent's `Worker:presented=false` group, i.e. a producer worker that never completes. Not traced further; unrelated to the 4 096 streak (parking-off gave the same set earlier).
2. Whole module: 8 passed, 35 failed (9.4 s); with `--test-threads=1`: 12 passed, 31 failed. Before the clock-stride and wake edits the same module was 19 passed, 24 failed, so 11 laws regressed with the new message `worker preparation requires its actual admitting source` (InvariantViolated, from `OriginalWorkerPageReservation`-side `validate`, 16 occurrences).
3. `-p semio-plugin-tests-03-2 -- extension_continuation_tests`: 9 passed, 0 failed.

### "Actual admitting source" regression: finding

- `a_table_cell_pick_publishes_presence_keyed_by_the_cell_id` run alone (RUST_BACKTRACE=1, SEMIO_RUNTIME_DIAGNOSTICS=1): PASSES. Control `a_dropped_selection a_table_cell_pick a_checkpoint_pins` (`--test-threads=1`): 3 of 3 pass.
- `a_parked_typed_operation_costs a_table_cell_pick` (`--test-threads=1`): both fail, and the second fails with the regression message. So the regression is a cascade: a law that fails inside an original caller context (here the typed-operation laws, including my parking laws, whose close faults) leaves thread-wide original/clock state behind (a panic skips the unwind cleanup), and every later law on that thread builds its worker preparation under a source binding that no longer matches (`OriginalSourceBinding::matches`, `⏱️context/🪪️binding`). The module has no per-test reset, so the damage spreads to later laws (alphabetical order: `a_table_cell_pick`, `reserved_undo_*`, `retained_presence_*`, `ui_tree_stamping_*`, ...).
- Which candidate: neither (a) nor (b) is shown to be the root cause. The trigger is the first failing law, and those laws fail on the slot leak above, which exists independently (it was in the pre-hold baseline). Candidate (a) (clock agent) could only have made the cascade visible if the stride fold changes a binding field (clock binding, clock source or deadline) that a poisoned thread now reports; not confirmed because the binding fields were not instrumented (no product edits allowed). Candidate (b) (parked op resumes under a later turn) is not needed to explain it: the cascade reproduces with only my parking law plus an unrelated law.
- Next step to confirm the field: add a temporary eprintln of the six binding fields in a test helper, or fix the first poisoner (the slot-leak close), after which the cascade should vanish; recheck with the control pair above.

## Slot-leak trace (2026-12-14)

The `[ROOT]` trace of `a_parked_typed_operation_costs` at `--memory=3500` could not run: `semio_plugin_tests_16` needs about 3622 MB and the grant is 3500 MB, so admission queued for over 510 s ("still waits for 122 MB of grant growth", with repeated "capacity growth worker exited"). No product edits were made. Root cause of the leaked slot (`live=1/64`, "Worker:presented=false") is still unknown. The trace needs `--memory=3700` or more. The temporary print was removed and the trace logs deleted.

## Slot-leak trace results (2026-12-14, 3900 MB, no product edits)

Law: `a_parked_typed_operation_costs...` after `settle_typed_operations` (the whole module ran, its filter matched the module name).

Live slot 0: `op 1088 'compositeEdit'`, stage `Retiring`, `result_page=Some`, presented (`page=true/true`), `retire_blocker=its result page retirement`. No worker, session, rejected source, producer request or retirement, cancel, terminal or foreign alias (`completion_strong=Some(2)` is the cell's own count). The only open close blocker is `tool_operations.is_empty()`. So nothing else holds it: the retirement step for its result page is never making progress.

Disproved: an unfunded grant. The caller context grant is items 16776902, copy 528038614, capacity 268328573, release 536832826, depth 4096; the operation's `retirement_demands` is copy 7793, depth 1. The silent zero-progress return in `result_page_retirement_step` (`plugin_turn_admitted` false) therefore cannot be the cause with this grant.

Open lead (not yet proven): `lease_retirement_ready` requires `result_page.is_none()`, so a Retiring operation that still holds its result page is only reachable through `granted_mounted_retirement_original` in `🪜️maintenance-ladder/📥️staging/🔄️full-operation/🦀️.rs`, whose demand branch (line 79) only handles `owned_child_group`. The next trace step needs a print inside `granted_mounted_retirement_original` / `retirement_step` (product source, so after 10:30) showing which branch returns `Progress(default)`.

No patch yet. Temporary prints removed; trace logs deleted.

## Slot-leak root cause trace, close path (2026-12-14, 3900 MB)

Chain, each step measured with temporary prints (all removed, ladder file back at HEAD):
1. The leaked slot is a CompositeEdit operation closing under `retire_destroyed_app`. The close pump faults `plugin.internal.zero-progress` after consecutive `Progress(default)` readings; `silent_gate_text` is `none`, so no yield and no unfunded quote.
2. The `[LADDER]` trace shows the normal close path progressing (result page released, `page=false`). The zero readings come from the lease branch of `granted_mounted_retirement_step` (`🪜️maintenance-ladder/📥️staging/🔄️full-operation/🦀️.rs`): `lease_retirement_step` returns an all-zero receipt on every step (72 in a row, demand cycling 0, 0, release 64, grant 40..64 items, so funding is not the cause).
3. The lease cursor (`ToolCancellationLeaseRetirement`, `♻️cancellation/📦️lease/🦀️.rs`) is in `parts` mode: `token_step` / `plugin_typed_owner_original` on the cancellation tokens and publication claims return zero receipts. That is a wait on a token or claim that another holder (the not-yet-completed producer worker, `Worker:presented=false`) still owns.
4. Reporting `copied_items: 1` for those steps (attempts r9/r10) hides the stall but never terminates: 23 passed / 20 failed, both parking laws end with "the destroyed app did not retire within its original caller bound". That is NOT a fix and was reverted. Without it the module is 19 passed / 24 failed (baseline) and the parking laws fail at the zero-progress fault.

Conclusion: the root cause is the producer worker (and its token/claim holders) never retiring on the close path, not the ladder, the grants or the parking fix. Next trace step: print `parts.token_blocked`, `parts.token_witness` and which token/claim index `token_step` selects in `ToolCancellationLeaseRetirement::close_step`, plus the worker session state of op id for the same instance (`worker_step_diagnostic`). The worker job-session admission (`🧵️job/👷️worker/🚪️session-admission`, "actual admitting source") is the other agent's area. No product fix applied; tree restored.

## Slot-leak root cause, lease token (2026-12-14, after the job worker fix)

Rerun after the `drive_step` fix: the whole module is still 12 passed / 31 failed (admitting source x16, slot live x4, zero-progress x1), so the cascade and the slot leak both persist. The parking law alone (`a_parked_typed_operation_costs`, 0.1 s, no cascade possible) still fails at the zero-progress close fault.

Measured in `ToolCancellationLeaseRetirement::close_step` (`♻️cancellation/📦️lease/🦀️.rs`, prints removed, file at HEAD):
- tokens 0 retire, token 1 (the operation scope token) moves into `CancelTokenRetirement`; tokens 2 and 3, five publication claims and the aliases stay held.
- Token 1 then reports `Blocked(SharedAlias)` on every step (22 of 22 in the last run; 64 identical readings in the previous trace): another strong reference to the operation scope token is still alive. Blocked is a zero receipt by design, so the close pump reads a stall.
- The typed operation itself has no session, no producer request (so `lease_retirement_ready` holds), no worker step and no refused source (`typed_operation_diagnostic`), so the extra strong reference is not owned by the operation.

The designed way to return the worker's alias is `return_session_cancel_alias` (`🧵️retained-command/🔄️full-operation/🦀️.rs:402`, called at lines 521 and 800), which runs only while the operation still holds its session and only if `has_original_cancel_alias_witness` is `Ok(true)` (false when `checked_out` is set). When the session is retired or detached without returning the alias (or the witness reports false), the alias stays inside the job/session and nothing in the close path ever drops it: the slot leaks and the lease can never retire.

Next check (job crates, so it belongs to the job worker agent): which `MountedWorkerJobSession` / worker job still holds the clone of the operation scope `CancelToken` after the operation has `session=None`, and why `has_original_cancel_alias_witness` was false or the alias step was skipped before that session retired (`🧵️job/👷️worker/🧰️mounted-and-batch-sessions/🦀️.rs:106,250`, `🧵️worker-job-session/🦀️.rs:164,167`). No product fix applied by me.

## Cancel-alias holder trace (2026-12-14, job crates opened for reading and prints)

Measured on `a_parked_typed_operation_costs` alone (0.1 s, no cascade possible):
- Before `settle_typed_operations` no operation is mounted; after it, op id 64 sits in `Retiring`, `session=false`, and its lease token node has `Arc::strong_count == 4` (lease token, scope token, plus two foreign strong references).
- During the lease retirement, tokens 0 and 1 share one node (same pointer). At `take token 0` the count is 3, at `take token 1` it is 2: exactly ONE foreign strong reference survives the close, and `CancelTokenRetirement` reports `Blocked(SharedAlias)` on it forever. The other foreign reference is released on the way (probably the authoring-identity effect token in the completion cell, `install_authoring_identity`).
- Ruled out as the surviving holder: the typed operation (no session, producer request, worker, rejected source), the latest-wins scope (`ToolLatestWinsScope`, no `lw` entry), the grants (items 40..64, copy 1 MiB), the silent gates (`gate=none`).
- Remaining candidates for the one surviving clone, all created from `lease.cancel_token().clone()`: the worker job request/session params cancel token (alias protocol `return_session_cancel_alias`, `🧵️job/👷️worker/🎟️authority/🦀️.rs:239,240,331`), a suspended publication future (`lease.token.clone()` in `📬️publication/🏃️mounted-run-and-pump` and `🔁️stall-witness-and-unit-advance`), or the reserved-commit path (`🧊️reserved-routes:192`).

The clone site cannot be told apart by reading or by counts. The decisive next step is a temporary backtrace on `CancelToken::clone` for this node (a one-line print in `⏳️async/⛔️cancel-token/🦀️.rs`, a crate outside the permitted list), which needs the coordinator's go. All prints removed; lease file at HEAD; test file restored to its helpers only.

## Cancel-token survivor, reading-only analysis (2026-12-14)

Both trace prints are gone: `⏳️async/⛔️cancel-token/🦀️.rs` is byte-identical to its saved copy (sha1 924890ccbb3c430f61bdcd6d6176d36b09d6c78c, `git diff` empty), the lease file matches HEAD, my retry loop is stopped by PID. The backtrace run never executed (host memory refusal), so the survivor is not yet named by measurement.

Measured facts (see the previous section): the lease token node (shared by the lease token and the operation scope token) has strong count 4 after `settle_typed_operations` (op `Retiring`, `session=false`), 3 when lease token 0 is taken into retirement, and its retirement reports `Blocked(SharedAlias)` for one foreign strong reference that never goes away.

Every site that adds a strong reference to that node, with its release protocol:
1. Local clones `lease.token.clone()` (`📬️publication/🏃️mounted-run-and-pump:212`, `🔁️stall-witness-and-unit-advance:175`, `🧷️command-routes/🧊️reserved-routes:192`): captured by an observer closure of one `run(...).await`, dropped at the end of that call. They survive only if the awaited future is suspended and stored; every mounted publication stage re-enters `run` per turn, so they are not retained across turns. Unlikely survivor.
2. `ToolLatestWinsScope.token` (`🎮️command/📥️admission:135`, `CancelTokenAlias::new(lease.cancel_token().clone())`): released by `latest_wins_commands.remove`. The diagnostic showed no `lw` entry for the op. Excluded.
3. `OriginalAuthoringEffect.token` (`📜️declaration/👷️job/🎯️completion-and-owned-context:15`): lives inside the shared completion `Cell.authoring` slot. `take_authoring_identity` drops it; otherwise only the LAST alias of the cell drops the payload (`🛬️lifted/♻️retirement`: "every other alias is a count decrement"). It is therefore released when the last holder of the cell (the producer job inside the worker session) is dropped. This is the most likely one of the two foreign references that IS released between settle and the lease stage (count 4 to 3). It is a survivor only if a completion alias outlives the session.
4. Worker job params alias (`🔌️plugin/👷️job/🚪️session:25`, `cx.admit_original_cancel_alias(&mut self.pending_cancel)`, then `BatchJobParams.cancel`). It is an alias of the ORIGINAL cancel token of the context that admitted the worker. It is returned through two different witnesses:
   a. `return_session_cancel_alias` in `full-operation` (`has_original_cancel_alias_witness(lease.cancel_token())`): explicit lease witness, runs on every `terminal_seen` step until the session is terminal-empty. Safe.
   b. `RefusedWorkerSource::close_step` (same file, close path): alias return is decided by `cancel.is_original_alias_witness(cx.original_cancel_token())`, i.e. by whichever context drives the close, and requires the "genuine original caller" binding. Driven by a context whose original cancel token is NOT the lease node (the runtime close pump and the fixture caller both run under their own tokens), the witness never matches, the alias cannot be returned and `CancelTokenRetirement` stays `Blocked` forever.
   The `Worker:presented=false` group and the earlier pump state (`session=false`, refused admission pending in phases "source"/"authority", ladder reading `GrantedMounted`) point at path (b): the producer's `RefusedWorkerSource` (pending or refused admission) is closed by the pump, not by the operation.
5. `OriginalCallerCapture` / `CapturedOriginalCaller` (`🧵️job/⏱️context/📸️capture`, `admit_alias` of the caller's token): returned only by `close_aliases` under the same `matches_return` binding to the caller context; those aliases are of the CALLER's token, not the lease node, so they matter only if the lease node is the caller token itself (true for mounted operation turns that step under the lease token).

Most likely survivor: 4b, the worker params/pending cancel alias held by a `RefusedWorkerSource` whose close is witnessed against `cx.original_cancel_token()` of a context that is not the lease node. The next measurement (after "chain done") should confirm it directly: print in `RefusedWorkerSource::close_step` whether `self.cancel`/`self.pending_cancel`/`self.params` is held and the result of `is_original_alias_witness(cx.original_cancel_token())`, plus the `[CLONE]` backtrace for node pointers matching the lease take. The candidate fix is to return that alias with the lease witness (as 4a does) instead of the driving context's token, or to close the refused source under the operation's own context, with a JSON law for the exact case "refused worker source closes under a foreign context".

## Final results: close-ladder drain order fix (2026-12-14)

Root cause (measured with the `CancelToken::clone` backtrace, node `ptr=523197483088`): `advance_latest_wins_admission_effect` gives the latest-wins registry a `ToolLatestWinsScope` holding a `CancelTokenAlias` (strong=3); `install_authoring_identity` adds the authoring token (strong=4) and releases it later. The registry's alias is the one foreign strong reference that survives, so `ToolCancellationLeaseRetirement` reports `Blocked(SharedAlias)` on the operation scope token forever. Live mode releases it through the registry scan once the operation's claim is finished; the close ladder released it only in the `LatestWinsKeys` rung, which `close_rung()` ranked AFTER `GrantedMounted`, the rung that is blocked on it. Drain-order deadlock, read by the pump as `plugin.internal.zero-progress`.

Fix (one rung line moved, plus its docstring): `🪜️maintenance-ladder/📥️staging/🔒️close-ladder/🦀️.rs`, `LatestWinsKeys` now precedes `GrantedMounted`. JSON law: `🧪️tests/🔣️.json` + `🧪️tests/🦀️.rs` in the same folder (`close_rung_order_tests`, package `semio-plugin-instance-ladders`): 1 passed.

Runs (CARGO_INCREMENTAL=0, `--memory=3900`, `--test-threads=1`):
- Reactor-turn package (before the fix, earlier run): 18 passed, 0 failed (needs a rerun against the final `typed_turn_moved` rule).
- Whole `plugin_builder_contract_tests_3` module with the fix: 26 passed, 17 failed (baseline 19 / 24; with my close-loop helper edits 12 / 31).
- Both parking laws pass: `a_parked_typed_operation_costs_no_poll_until_an_input_arrives_and_then_resumes_at_once`, `a_zero_progress_typed_operation_parks_and_resumes_within_one_turn_of_its_input`.
- Control pair (`a_dropped_selection_publishes_a_cleared_presence_update`, `a_table_cell_pick_publishes_presence_keyed_by_the_cell_id`, `a_checkpoint_pins_its_children_and_a_checkout_cascades_back_to_them`): all pass. Note the filter form matched the whole module, so these counts are module-wide.
- `extension_continuation_tests` (`-p semio-plugin-tests-03-2`): 9 passed (earlier run, before the fix).
- Gone: zero-progress close fault, "original caller bound", and all 16 "actual admitting source" errors.

Still failing (17 laws, not caused by the parking fix and not by this ladder order): 4 end with "1 of 64 typed-operation slots live" (slot-release laws: `a_settled_a_replaced_and_a_cancelled...`, `a_status_only_host_call...`, `every_admitted_typed_operation_slot...`, `a_mounted_typed_operation_never_parks...`); the rest fail on child-member close (`ClosingChildMember`), result-page counts, host-crossing batching and checkpoint cursor assertions, which belong to the other agent's G1-G7 list.

Temporary prints (`CancelToken::clone`, lease, refused worker source) were restored byte-identically: cancel-token sha1 924890ccbb3c430f61bdcd6d6176d36b09d6c78c, `git diff` empty for those three files.
