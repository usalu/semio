# Remaining laws of `plugin_builder_contract_tests_3` (2026-12-14)

Status: STATIC analysis only. The confirming run (`T/🗑️generated/run1.txt`, `--memory=3900`) is still queued behind the wasm rebuild; nothing here was measured by it. Failure texts below come from the last full log, `🗑️generated/plugin-tests-3/run24.log` (Dec 13, 21 failed), which predates the close-ladder fix; the current 17 are a subset plus the laws the other agent edited in the working tree since (`typed-operation-slots`, test host `renew_host_turn`). Freeze: no file under `🧰️framework`, `✏️s` or `🌎️hub` is edited until "rebuild done". `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

Verdict key: LAW = the law contradicts a documented product contract (fix the law). PRODUCT = product is wrong. OPEN = needs the run.

## Group A: lazily issued cancellation lease read as if it existed at admission (LAW, certain)

Laws: `retained_latest_wins_registered_dispatch_rebases_worker_and_publishes_real_document` and `microsecond_registered_factory_dispatch_preserves_exact_half_ms_fake_clock` (panic `Option::unwrap() on None`, host line 61), `typed_operation_ingress_pre_admits_the_exact_slot_before_it_mints_an_operation_id` (panic `pending cancellation lease`, host line 224), and the cancelled leg of `a_settled_a_replaced_and_a_cancelled_typed_operation_all_release_their_exact_slot` (same `expect`, reached only once Group D is fixed).

Root cause: `PendingLatestWinsCommand.lease` is `None` after admission. It is issued by the first `advance_latest_wins_command_one` turn (`P/🎮️command/📥️admission/🦀️.rs:311 admit_original_lease`; `P/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs:56-62`). The struct documents it (`cancel_requested`: "A user cancel that arrived before the pending command owned its cancellation lease; the lease is cancelled the moment it is issued"). The test host reads or cancels `lease` straight after `admit_fixture_typed_action`. Product is right; the host helper must drive the advance until the lease exists.

Patch A, file `P/🪝️mounts/👥️wp3-owners/🧪️test-hosts/🧵️retained-command/🦀️.rs`.

A1, add the helper. old (unique, 4 spaces indent):
```
    fn fixture_cancellation_lease<A: ArtifactApp>(
```
new:
```
    /// 🔖️ Drives the front pending keyed command until it owns its lazily issued cancellation lease, so a law can read or cancel it.
    async fn issue_pending_lease<A: ArtifactApp + Default>(app: &mut VcsArtifactApp<A>, id: u64, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, cx: &mut semio_framework_job::StepContext<'_>) {
        for _ in 0..artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
            if app.tools.latest_wins_commands.get(id).expect("the admitted keyed command").lease.is_some() { return; }
            app.typed_ctx().advance_latest_wins_command_one(mounted_policy.preparation, cx).await.unwrap();
            if let Some((_, grant, progress, _)) = app.take_typed_operation_preparation_receipt() { assert_eq!(grant, mounted_policy.preparation); assert!(progress.fits(grant)); }
            plugin_job_yield_once().await;
        }
        panic!("the pending keyed command never owned its cancellation lease");
    }
    fn fixture_cancellation_lease<A: ArtifactApp>(
```
A2, keyed dispatch (line 61). old:
```
            let old_key = app.tools.latest_wins_commands.get(next_id).unwrap().lease.as_ref().unwrap().key.clone();
```
new:
```
            issue_pending_lease(&mut app, next_id, mounted_policy, cx).await;
            let old_key = app.tools.latest_wins_commands.get(next_id).unwrap().lease.as_ref().unwrap().key.clone();
```
A3, pre-admission. old:
```
        app.tools.latest_wins_commands.get_mut(operation_id).expect("the pending keyed command").lease.as_ref().expect("pending cancellation lease").cancel();
```
new:
```
        issue_pending_lease(&mut app, operation_id, mounted_policy, cx).await;
        app.tools.latest_wins_commands.get_mut(operation_id).expect("the pending keyed command").lease.as_ref().expect("pending cancellation lease").cancel();
```
A4, cancelled leg of the slot-release law. old:
```
        let pending = *app.tools.latest_wins_order.items.front().expect("the admitted keyed command owns its exact pending slot");
```
new:
```
        let pending = *app.tools.latest_wins_order.items.front().expect("the admitted keyed command owns its exact pending slot");
        issue_pending_lease(&mut app, pending, mounted_policy, cx).await;
```
Law value: these four are already the JSON-backed fixtures `🧪️tests/🧫️fixtures/🔗️tool-latest-wins-integration.json` (keyed dispatch) and the existing laws; no new behaviour, so no new fixture.

## Group B: the fixture close driver does not use the covering close grant (LAW, certain)

Laws with `ClosingChildMember` stuck: `maximum_child_public_dispatch_reaches_first_continuation_without_clone_or_encode` (log: "did not reach its exact terminal-empty witness after 4173 turns (77 active, 4096 consecutive idle) ... rung ClosingChildMember", last quote `release_bytes: 4194304` against a 1 048 576 grant) and every other law that closes a composed fixture holding a child with a 4 MiB label.

Root cause: the child's `String` label is one indivisible 4 MiB release (`MAXIMUM_CHILD_PROBE_BYTES`), quoted by `ChildMemberRetirement::retirement_demands` through `member.close_owned_demands`. The production close (`P/🧵️instance/🔌️plugin-app-impl/🦀️.rs:164-170 mounted_owner_close_step`) funds a demand above the baseline batch with `semio_plugin_mounted_owner::covering_close_grant(loan, baseline, demand, cx.retained_grant())` (`P/🏇️mounted-owner/🦀️.rs:41`, with its own laws in `🏇️mounted-owner/🧪️tests`). `close_registered_fixture_app` instead drives every step under the bare `mounted_policy.close` (1 MiB release), which can never fund it, so the idle streak runs out. The fixture driver must mirror the production driver.

Patch B, file `P/🧪️testing/🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs`, function `close_registered_fixture_app`.

B1. old:
```
        let grant = fixture_close_grant(mounted_policy);
        let work_before = cx.original_work_units_spent();
```
new:
```
        let baseline = fixture_close_grant(mounted_policy);
        let mut grant = baseline;
        let work_before = cx.original_work_units_spent();
```
B2. old:
```
            let demand = app.close_retirement_demands(grant.maximum_copy_bytes)?;
            let available = semio_plugin_ownership::bounded_ownership::original_lifecycle_grant(cx, grant);
```
new:
```
            let demand = app.close_retirement_demands(baseline.maximum_copy_bytes)?;
            grant = semio_plugin_mounted_owner::covering_close_grant(baseline, baseline, demand, cx.retained_grant());
            let available = semio_plugin_ownership::bounded_ownership::original_lifecycle_grant(cx, grant);
```
`progress.fits(grant)` after the inner loop then checks the covered grant, which is what the step ran under. Check the crate already depends on `semio_plugin_mounted_owner` (it names `MountedOwnerPolicyV1` in the same file: yes).

If the run shows the child-member quote still unfunded after B (the covering ceiling is `cx.retained_grant()`, which was 531 MB release in the log, so it should not), the PRODUCT fallback is to make the retired `String`/label release in `release_bytes <= grant` slices in `🔨️modules/🌱️value/♻️retirement`; another agent is editing that tree right now (`retirement/🦀️.rs`, `array/🧪️tests/plain.rs` modified), so do not touch it.

## Group C: transient store law expects the removed replacement root (LAW, certain)

Law: `keyed_fixture_no_state_disposers_and_retirement_factories_close_live_owners`, panic `live transient root remains` (`🏪️store/🫧️ephemeral/🌫️transient-and-interaction-stores/🦀️.rs:48`, `current_root`).

Root cause: `TransientStoreDisposer::close_step` (`P/🫧️transient/🧵️publication/🦀️.rs:419`) calls `begin_close_retirement`, which `take()`s the root: "Moves every original root and tracked read into close custody without a replacement allocation" (store lines 364-372; `begin_retirement`, the replacing variant, has no callers and "Closed stores retain no substitute root"). The law still calls `transient.current_root()` after the first funded step and asserts a replacement root plus `generation_now()==0`. The documented witness is `close_terminal_is_empty()`.

Patch C, file `P/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🔚️close-turn-wire-input-and-no-state-disposers/🦀️.rs`.

C1. old:
```
            if !std::sync::Arc::ptr_eq(&original_transient_root, &transient.current_root()) {
                break;
            }
```
new:
```
            if transient.close_terminal_is_empty() {
                break;
            }
```
C2. old:
```
        assert!(!std::sync::Arc::ptr_eq(&original_transient_root, &transient.current_root()));
        drop(original_transient_root);
```
new:
```
        assert!(transient.close_terminal_is_empty(), "closing moves the root into custody and leaves no substitute");
        drop(original_transient_root);
```
The starved-grant loop above keeps its `ptr_eq` (no funded step has run there, so the root is still resident).

## Group D: typed operation stays in `Worker` stage for the whole law (OPEN, 4 + 3 laws)

Laws: `a_settled_a_replaced_and_a_cancelled_...`, `a_status_only_host_call_finishes_...`, `every_admitted_typed_operation_slot_is_released_...`, `an_admitting_host_call_hands_back_the_terminal_lane_it_earned`, `a_mounted_typed_operation_never_parks_a_turn_that_reports_no_runnable_work`, and `a_batching_turn_grant_drives_a_typed_operation_in_far_fewer_host_crossings_...` ("the operation reaches its terminal page under a 30-item turn grant" after 8 192 crossings). Census in every case: `["0:mounted <id>:Worker:presented=false"]`.

Facts established statically:
- The fixtures never go through the reactor turn, so `typed_turn_moved`, `settle_ring_step`, `INTENT_GATE`/`FORMS_GATE` and the 4 096-unit park streak (`P/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs:366`) are NOT in this path. `drive_host_typed_continuations` and `drive_host_call_with_deferred_acks` call `app.advance_typed_operation_publication` directly; `has_runnable_tool_operation` is true for every `Worker` stage (`owes_guest_step`). The `parked at None` text confirms the scan never reported idle: the law ran its whole budget with the worker runnable and not finishing.
- So the product path is `advance_typed_operation_publication_unit` -> `drive_typed_operation_worker` (`P/🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs:55`) -> `MountedTypedCommandFullOperation::drive_worker_step`. That loop `break`s the moment a step reports default progress, and each fixture continuation only offers one `plugin_job_yield_once()` between turns.
- The other agent has already moved all these laws to a 64-item grant (`INTERACTIVE_COMPONENT.preparation`, was `maximum_items: 1`) and added `renew_host_turn` before each continuation (working tree, uncommitted). The Dec 13 log predates that, so Group D may be partly or wholly cured; it must be re-measured before any patch.

Hypotheses, in order of likelihood:
- D1 (LAW/fixture): the worker is a real pool thread job (`process_worker_pool`); 512 continuations separated by one `yield_now` finish in microseconds, before the pool thread publishes the job outcome. The same law with a 30-item grant never reaches its terminal page in 8 192 crossings, which a pure timing race would also explain only if the pool starves. Confirm: print `session.checked_out_outcome()`/`worker_semantic_pending` (existing `[TRACE]` via `SEMIO_RUNTIME_DIAGNOSTICS=1`) at the end of `released_slot_census`; if the job completed late, add a bounded real-time wait (`std::thread::sleep(1ms)` per continuation up to the 60 s wall the identity authority already uses) in `drive_host_*` after a zero-progress continuation. Law-side, no product change.
- D2 (PRODUCT): `drive_worker_step` returns default progress on a funded turn because the `validate_original_producer_source` gate or the producer admission (`worker_resume_pending`, `terminal_seen && session.close_step` `Blocked`) waits for a handback that nothing performs after the "drive_step" worker fix. Confirm via the `[ROOT]` print named in `📓️reactor-fix-1212.md`; the slot census `presented=false` + `Worker` + `terminal_seen`? decides it. Fix would be in `P/🧵️retained-command/🔄️full-operation/🦀️.rs` (frozen), with a JSON law next to `🧪️tests/🔬️app-typed-command-full-operation`.
- D3 (LAW): after Group A the cancelled leg first needs the lease. Not the cause of the Worker census.

Decision rule: after the run, if Group D laws still fail with `Worker:presented=false`, rerun one law with `SEMIO_RUNTIME_DIAGNOSTICS=1 RUST_BACKTRACE=1` and read the `[TRACE] typed-operation silent units` gate text (`StepContext::silent_gate_text`); `none` means D1 (timing), a named gate means D2 at that gate.

## Group E: child root maintenance reclaims the lying owner (OPEN, 1 law)

`child_root_maintenance_requires_terminal_empty_before_reclaim`: turn 41 from stage 4 answered `Progress(copied_items:1, copied_bytes:1472)` and left `child_content_retirements` empty, before the named fault. The law's own contract (docstring above it) is that the registry authority never leaves without the terminal witness, a refusal arrives by name. The close rung `ClosingChildMember` (`P/🧵️instance/🏁️close-maintenance/🔒️close-ladder/🦀️.rs:199`) already refuses `Complete` without `terminal_is_empty`. Hypothesis: the fixture's lie (`TestSnapshotRetirement`, "spent" after one use) is consumed by a path that does not check the witness (the owned-store/`ChildMemberRetirement` close or the maintenance stage that runs before the child-content stage), so the checked stage meets an honest owner and legitimately empties the registry. That makes the product answer correct and the law's expectation of the lie reaching the checked stage stale after the close-rung reorder. PRODUCT only if the unchecked path can drop the authority on a lie. Confirm by printing which stage consumed the lie (`install_test_snapshot_retirement` counter); the quoted law is a JSON-less Rust law, add its fixture with the fix.

## Group F: `app_close_step_drains_at_most_one_segment_and_one_chunk_budget` (OPEN, 1 law)

Assertion `demand.release_bytes == ARTIFACT_OUTPUT_CHUNK_BYTES, "the ladder parked before its segmented-download rung"` got `0`: with a sub-chunk release grant the ladder answers default progress on a rung whose quote is release 0. In the fixture (`close_started`, cursors set past media), the rung order of `close_rung()` (`P/🪜️maintenance-ladder/📥️staging/🔒️close-ladder/🦀️.rs:~615`) puts `LatestWinsKeys` (quote depth 1, release 0, `🧵️instance/🏁️close-maintenance/🔒️close-ladder/🦀️.rs:66,177`) before everything. Hypothesis: `latest_wins_keys.terminal_is_empty()` is false for the fresh fixture app (its fixed key table is not yet drained) and `advance` returns `Progress(default)` under the `maximum_items: 1` sub-chunk grant, so the law parks on it instead of the segment rung. Moving this rung earlier (the Dec 14 fix) is what exposed it. If so the law is stale: it must walk past rungs that quote release 0, i.e. only count a stand-still as "parked" when `demand.release_bytes > 0`. Patch candidate (law, after confirmation): in the `Progress(default)` arm replace the assert-then-break by `if demand.release_bytes == 0 { continue; }` followed by the existing assert. Confirm by printing `app.close_diagnostic()`/`close_rung()` in that arm.

## Group G: runtime continuation laws on `plugin_continue_typed_operations` (OPEN, 5 laws)

`concurrent_typed_operations_hand_every_presentable_page_to_one_turn` ("each of the 4 admitted operations owes at least one result page, saw 0"), `a_many_mutation_publication_folds_every_mutation_and_is_never_terminated_as_stalled` ("owes a terminal result page, saw 35200 publication units"), `a_host_crossing_outranks_every_background_hold_on_the_same_app`, `retained_operation_continues_after_command_admission_until_publication_and_retirement` ("a 0-receipt operation spent 100000 continuation turns (ceiling 1) ... (true, false, true) x N"), `shared_retained_command_checkpoint_resumes_exact_cursor_and_cancels_with_bounded_close` ("work checkpoint after one custom cursor step").

These do use the reactor-side scan, so the new park logic is in scope. Static findings:
- A fresh cell cannot start parked: `typed_input_epoch` starts at 1 and `typed_parked_epoch` at 0 (`P/⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🗃️instance-registry/🦀️.rs:330`, `🛎️app-cell/🦀️.rs:222`), `0` meaning not parked. The park needs 64 affirmative-wait units or 4 096 unmoved units (`TYPED_OPERATION_*_PARK_STREAK`), so a 4-operation law of a few dozen turns is not parked by the streak. "saw 0 pages" therefore means the loop left through `!more && !pages_pending` or ran its bound without a page, not a park.
- G1 (OPEN): the law builds `PluginRuntime` with a `maximum_items: 1` policy and never calls `runtime.note_input()` in the loop (only `settle_typed_operations` and the parking laws do). If any unit of the first turns is `quiet && funded`, `park_typed_operations` stamps the current epoch and the instance is skipped until the next `note_input`; `scan.runnable` is then false and the law breaks with 0 pages. Under a one-item grant a first unit that only advances admission (`LatestWins` unit) leaves fuel/stock unchanged only if it spends nothing, which `typed_operation_unmoved` allows when fuel dropped by at most the one-unit minimum charge. A one-item turn that spends exactly the lifecycle minimum is thus "unmoved". Confirm: log `cell.typed_idle_streak` and `runtime.typed_operations_parked(cell)` after each `plugin_continue_typed_operations`. If the streak reaches the awaiting threshold of 64 inside the law's few turns, the product's `awaiting` flag is being set by `note_awaiting_input` on a unit that is actually progressing (admission refused path `worker:admission-refused`, `full-operation:~470`), which is PRODUCT: a refused admission under a starved 1-item grant is not "awaiting an external input".
- G2 (LAW): `retained_operation_continues...` collects `(runnable, contended, produced)` for 100 000 turns with `produced=true` every time and ceiling 1: the operation is runnable and publishing each turn without terminating, which is the many-mutation signature (35 200 units for 4 400 mutations = 8 units per mutation) and the "one publication unit per host round trip" pacing the law forbids. With the 1-item grants these laws pass (`maximum_items: 1`), each fold unit costs a turn; the other agent's `original_construction_floor_items()` (30) shows the quote moved. Hypothesis: the law constants (`ceiling 1`, `35 200` bound) predate the settled-turn quote and need the same `original_construction_floor_items()` scaling the batching law got. Confirm by comparing units per mutation at 1 vs 30 vs 64 items; if units/mutation falls with the grant the law is stale, if constant the PRODUCT lost batching in `advance_typed_operation_publication_unit` (the `INTERACTIVE_TURN_WORKER_PUMPS` loop `break`s on `cx.retained_progress()==before`).
- G3: `a_host_crossing_outranks...` failed on `OriginalFixtureCaller::retire` ("caller retirement exceeded its supplied turn bound"), i.e. the destroyed app was left unretired. That is the stale close loop already patched in the earlier ticket (`retire_destroyed_app` + `settle_typed_operations` exist in the working tree) and may now pass; re-measure first.
- G4 checkpoint: `work checkpoint after one custom cursor step` is an `expect` on a retained-command checkpoint after exactly one step; the retained-command job changed (`retained-command-job` modified). OPEN, needs the backtrace.

## Group H: mounted owned child publisher (OPEN, LAW likely, 1 law)

`mounted_owned_child_laws::mounted_owned_child_actual_publisher_commits_original_parent_and_children_before_result_ack`: fault `existing child edit requires its retained original command authority` (`P/🧩️composition/📬️publication/🤝️group/📦️owner/🦀️.rs:164`). The product requires the child edit's emit to carry an `OriginalChildEditorCommandAuthority` with a child-revision stamp (`OwnedChildEmit::authority().stamp()`) for every non-new member. The law's driver (`🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/📦️driver/🦀️.rs`) hand-builds the `MountedTypedCommandFullOperation` and passes the caller's `emit` straight in, bypassing the typed command ingress that stamps it. Documented contract = the stamp requirement, so the LAW is stale: the caller of `test_mounted_original_owned_publication` must obtain the emit from the real child-edit command path (or construct the authority) rather than a bare `Emit`. Confirm by reading the caller `mounted_owned_child_laws` in `🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs` for how `emit` is built; new-member emits (`new_member`) skip the check.

## Mapping to the 17 failures

Certain and patched: A (3 now, +1 later), B (1+), C (1). Open: D (6), E (1), F (1), G (5), H (1). Where counts differ from the run, the run decides; after the run, intersect with this grouping and drop the groups that pass.

## Order of work after "rebuild done"

1. Apply A, B, C (three files). Rerun the module; record counts.
2. For what remains, apply the D decision rule, then E/F/G/H confirmations; patch what is LAW, report what is PRODUCT with the exact file and line.
3. Rerun `extension_continuation_tests` (`-p semio-plugin-tests-03-2`), `semio-plugin-reactor-turn`, and `semio-plugin-mounted-owner` tests (they cover `covering_close_grant`).

# Measured run (2026-12-14 19:50, `🗑️generated/run3.txt`, `-p semio-plugin-tests-16`, `--memory=3900`, `--test-threads=1`): 26 passed, 17 failed

Note: `-p semio-plugin` runs 0 tests (module is mounted in `semio-plugin-tests-16`); the first two submissions were invalid (wrong cwd, wrong package).

Measured failures, 17: `a_batching_turn_grant...`, `a_many_mutation_publication...`, `a_mounted_typed_operation_never_parks...`, `a_settled_a_replaced_and_a_cancelled...`, `a_status_only_host_call...`, `app_close_step_drains...`, `child_root_maintenance_requires...`, `concurrent_typed_operations_hand...`, `every_admitted_typed_operation_slot...`, `keyed_fixture_no_state_disposers...`, `maximum_child_public_dispatch...`, `microsecond_registered_factory...`, `mounted_owned_child_actual_publisher...`, `retained_latest_wins_registered_dispatch...`, `retained_operation_continues_after_command_admission...`, `shared_retained_command_checkpoint...`, `typed_operation_ingress_pre_admits...`.

## Confirmed by the run (patches A, B, C stand as written above)
- A confirmed: `microsecond_...` and `retained_latest_wins_...` panic `Option::unwrap() on None` at host line 61; `typed_operation_ingress_pre_admits...` panics `pending cancellation lease` at line 224.
- B confirmed: `maximum_child_public_dispatch...` identical to the Dec 13 text (4173 turns, `ClosingChildMember`, quote `release_bytes: 4194304` against a 1 MiB grant).
- C confirmed: `keyed_fixture_no_state_disposers...` `live transient root remains` (store line 48).
- H confirmed unchanged: `existing child edit requires its retained original command authority`.
- E confirmed unchanged (turn 41, stage 4, registry empty), F confirmed unchanged (`left: 0`).

## Group D re-measured: the Worker stall is gone; two new causes remain (4 slot laws + batching)
After the other agent's grant/renew edits the census is no longer `Worker` but:
- `a_mounted_typed_operation_never_parks`, `a_settled_a_replaced...`, `every_admitted_typed_operation_slot...`: `["0:mounted <id>:Retiring:presented=false"]` after 512 continuations. The page was published and acknowledged; the operation then sits in `Retiring` forever although `has_runnable_typed_operations()` stays true (Retiring owes a guest step), so the drive loop spends all 512 turns without retiring it.
- `a_batching_turn_grant...`: `[CROSSINGS] one-item grant 8192, batched grant 8192`: both runs reach the terminal page (line 503 passes) and then burn the whole 8 192 cap because the operation never leaves `Retiring` (the loop only ends when nothing is runnable).
- `a_status_only_host_call...`: `["0:mounted 1280:AwaitingAck:presented=true"]` after 89 continuations, `parked at Some(87)`: separate harness cause, see D2.

### D1 (PRODUCT, high confidence, unverified): the latest-wins registry alias is only released by maintenance stage 17, so a live `Retiring` operation cannot finish on the publication path alone
Evidence: `ToolCancellationLeaseRetirement` reports `Blocked(SharedAlias)` on the operation scope token (measured on the close path, `📓️reactor-fix-1212.md` "Cancel-token survivor"): the one foreign strong reference is the `ToolLatestWinsScope.token` alias stored in `tools.latest_wins_keys` (map key -> scope, `P/🎮️command/📥️admission/🦀️.rs:135`). The only live code that removes a finished entry is the idle scan at the end of `ToolLatestWinsRegistry::advance` (`let finished=scope.claim.is_finished(); if finished {self.update=Some(map.begin_remove_shared(..))}`), and the only live caller of `advance` is maintenance stage 17 (`P/🪜️maintenance-ladder/🦀️.rs:150`) plus the close rung. The slot laws deliberately call NO `maintenance_step` ("a slot the host cannot release on this path alone is a leak"), and `advance_typed_operation_publication_unit`'s `Retiring` arm only calls `retire_typed_operation_run`. So with the cooperative rotation absent the slot has no release path the turn driver walks: exactly the law's stated contract. The earlier close-ladder reorder fixed the same dependency for close, not for live retirement.

Patch D1 (product, after "rebuild done"), file `P/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🔁️stall-witness-and-unit-advance/🦀️.rs`, `Retiring` arm of `advance_typed_operation_publication_unit`. old:
```
            record_typed_operation_unit(TypedOperationUnitKind::Retirement);
            return self.retire_typed_operation_run(operation_id,cx);
```
new:
```
            record_typed_operation_unit(TypedOperationUnitKind::Retirement);
            self.retire_typed_operation_run(operation_id,cx)?;
            if self.tools.tool_operations.get(operation_id).is_some_and(|operation| operation.stage == MountedTypedCommandFullOperationStage::Retiring) { self.advance_latest_wins_keys_one(cx)?; }
            return Ok(());
```
plus the helper in the same `impl TypedCtx` block (mirrors maintenance stage 17, one funded unit, quote-gated by `advance_demands`):
```
    /// 🗝️ Advances the latest-wins registry frontier by one funded unit so a retiring operation whose finished claim still pins its scope token releases it on the publication path, never only on the maintenance rotation.
    fn advance_latest_wins_keys_one(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        let grant=semio_plugin_ownership::bounded_ownership::original_plugin_turn_grant(self.mounted_policy.maintenance,cx.retained_grant());
        semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,grant,|effect|self.tools.latest_wins_keys.advance(effect).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from))?;
        Ok(())
    }
```
(Verify the exact `plugin_effect_close` signature against `P/🪜️maintenance-ladder/🦀️.rs:150` before applying; copy its call shape verbatim.) The registry scan walks one entry per unit and only retires entries whose claim `is_finished()`, so it cannot disturb a live sibling; each unit is bounded by `advance_demands`.
JSON law (required for a behaviour fix): `🧪️tests/🔬️app-typed-command-full-operation/📌️document-cancellation-and-latest-wins-keys/` gets one fixture case, "a retiring operation releases its latest-wins scope token on publication units alone": admit one keyed operation, drive only `advance_typed_operation_publication_one` (no maintenance), assert `live_typed_operation_slots()==0` within N units. Its third-party counterpart is the plain `Arc::strong_count` of the token. The four slot laws plus the batching law are the integration witnesses.
Confirm first (no edit needed): in the stuck state print `app.tools.latest_wins_keys.map.len()` and `Arc::strong_count` of the op's token; map length 1 with the claim finished confirms D1. If instead the lease is `Blocked` for another reason, the `[TRACE] ... retire_exit` notes (`note_retire_exit`) name it.

### D2 (LAW, high confidence): the deferred-ack harness counts an owed acknowledgement as "parked" and loses un-delivered tokens between host calls
In `drive_host_call_with_deferred_acks` (`P/🪝️mounts/👥️wp3-owners/🧪️test-hosts/🧵️retained-command/🦀️.rs`): `parked` is set when `!runnable && has_pending_typed_operations()`, but an operation in `AwaitingAck` with its page presented is by design not runnable (`owes_guest_step`, `⏳️ack-wait`), and the doc of `next_advanceable_typed_operation` says the host keeps the turn in more-work through the acknowledgement event it owes. So `parked: Some(87)` fires at the first presented page (87 turns of ladder before it), failing `a_mounted_typed_operation_never_parks...` regardless of D1. Second defect: `acknowledgements` is a local `Vec`; a status-only call (`stop_at_idle=true`) returns with the token undelivered and the next call starts with an empty vec, so the `drain` call cannot ack: `AwaitingAck:presented=true` left (`a_status_only_host_call...`). Real host: the `Event::Message` ack rides the next call.
Patch D2 (same file):
D2a. old:
```
            let runnable = app.has_runnable_typed_operations();
            if !runnable && app.has_pending_typed_operations() {
                parked.get_or_insert(spent);
            }
```
new:
```
            let runnable = app.has_runnable_typed_operations();
            if !runnable && acknowledgements.is_empty() && app.has_pending_typed_operations() {
                parked.get_or_insert(spent);
            }
```
D2b, carry the undelivered tokens to the next host call. Add field to `HostCallCensus` and a parameter: change signature `drive_host_call_with_deferred_acks(..., stop_at_idle: bool, ...)` to take `carried: Vec<TypedOperationResultToken>` and initialise `let mut acknowledgements = carried;`, return `acknowledgements` in `HostCallCensus { ..., owed: acknowledgements }`; callers pass `Vec::new()` except the status-only law's second call, which passes `first.owed`. Exact callers: `never_parks`, `completes_under_a_status_only_host_call` (two calls), `lands_its_edit...`, `batches_worker_steps...` (all pass `Vec::new()` for the first call). In `completes_under_a_status_only_host_call` bind the first call as `let first = ...; let HostCallCensus { spent, parked, terminal, .. } = ...` and use `first.owed` for the drain call.
Do D2 only after D1: with D1 unfixed the Retiring stall hides it.

## Group G re-measured: the runtime-scan harnesses stop at the first parked scan and never wake the operation (LAW, high confidence): 3 laws
`a_many_mutation...`: now "saw **67** publication units" (was 35 200): the loop ends when `!(scan.runnable||scan.contended||pages_pending)`. 64 affirmatively-waiting units park the instance (`TYPED_OPERATION_IDLE_PARK_STREAK=64`, set by `note_awaiting_input` at `retained-command-job:616` for a Pending work step that moved nothing), the 65th scan reports `runnable:false`, the law reads "nothing left to do" and breaks with the operation still alive (`[TRACE] typed-operation slots live=1/64`). `concurrent_typed_operations...`: "saw 0 pages" is the same break with all four operations parked before the first page. `retained_operation_continues...`: "the actor must remain runnable until its terminal result" (line 93) is the same break (`!more` with `terminal` false). By the documented design (`ParkGate`, `note_input`, `typed-spin-wake-1214.md`) a parked operation is stepped again only after an input epoch, which in production is the host's wake from the worker; these three harnesses poll without any wake source. The two parking laws in the same module already model it (`runtime.note_input()` each turn).
Patch G (law). In each of the three loops, where the scan says nothing is runnable but the app still owes typed-operation work, wake instead of leaving:
G1 `a_many_mutation...` old:
```
            if !(scan.runnable || scan.contended || pages_pending) {
                break;
            }
```
new:
```
            if !(scan.runnable || scan.contended || pages_pending) {
                if !cell.instance.lock().unwrap().app.has_pending_typed_operations() { break; }
                runtime.note_input();
                std::thread::yield_now();
            }
```
G2 `concurrent_typed_operations...` old (in its loop, file `🛂️continuation-publication-and-host-crossing`):
```
            if !more && !pages_pending {
                break;
            }
```
new:
```
            if !more && !pages_pending {
                if !cell.instance.lock().unwrap().app.has_pending_typed_operations() { break; }
                runtime.note_input();
            }
```
G3 `retained_operation_continues...` (file `📍️retained-operation-close-and-checkpoint`) old:
```
            if !more {
                assert!(terminal, "the actor must remain runnable until its terminal result");
```
new:
```
            if !more && !terminal && cell.instance.lock().unwrap().app.has_pending_typed_operations() {
                runtime.note_input();
                std::thread::yield_now();
                continue;
            }
            if !more {
                assert!(terminal, "the actor must remain runnable until its terminal result");
```
Their later assertions (`spent <= receipts + SLACK`, `crossings==pages`, `widest==1`) then see the real counts. If, after G, the operation is still reported not runnable without a terminal page for more than the 64-unit streak, the PRODUCT question becomes whether `note_awaiting_input` at `retained-command-job:616` is right for a Pending step whose work cursor DID advance: the `waiting` test there is `retained_progress==before && fuel==fuel`; a cursor step that spends nothing is classified as waiting and also skips `checkpoint_due()` and `preview()` (the `waiting` arm of `match step`). That contradicts `shared_retained_command_checkpoint...` only if its work returned Pending; the test work returns `Progress`, so that law is independent (G4).

## Group G4 `shared_retained_command_checkpoint_resumes_exact_cursor...` (OPEN, unchanged)
No checkpoint with state bytes `[4]==3,[5]==1,[48]==1` within 64 job turns. The test work returns `Progress` for cursor steps (so `checkpoint_due()` runs), hence the byte offsets or the cadence of `checkpoint_due` is what moved. Confirm by dumping the first checkpoint's `bytes[..64]` in the `FixtureStepOutcome::Checkpoint` arm. If only the layout moved, update the three offsets from the dump and cite the wire schema; if no checkpoint is emitted at all, PRODUCT in `retained-command-job` (`checkpoint_due`).

## Updated order after "rebuild done"
1. Patches A, B, C (certain). 2. D1 product patch + its JSON law, then D2 (harness). 3. Patch G1-G3. 4. Remaining OPEN: E, F, G4, H, with the stated confirmations. Rerun the module after each step; report counts.

## Run 4 and 5 measured (after patches A, B, C, D1, D2, G1-G3, loan helper, fault-page wait)

Module `plugin_builder_contract_tests_3` in `semio-plugin-tests-16`: 30 passed, 13 failed (baseline run 3: 26/17). Source edits are frozen until "rebuild done"; everything below is held.

Converted to passing: the three typed-operation-slot laws (D1, Retiring stall fixed by releasing the latest-wins scope token on the publication path), `maximum_child_public_dispatch` (B), the close-turn transient laws (C partly).

### Still failing (13) and measured evidence

| Law | Panic | Verdict |
|---|---|---|
| a_batching_turn_grant... | one-item grant 149 crossings, batched 135 | Law stale: both runs now pay the same construction floor (`original_construction_floor_items()` about 30). The halving bar must compare post-floor crossings, or the one-item grant must be raised to the floor. Product behaves as quoted. |
| a_many_mutation... / concurrent_typed_operations... | 35200 units with no terminal page / saw 0 pages | Product trace: `typed-operation silent ... gate=worker:admission-refused`, op 'compositeEdit' Worker, `rej=true/true`, no page, no result. The operation is rejected at worker admission and never retires. The laws use a `maximum_items: 1` runtime; the trace shows grants of 64 and 30 items, so the law runtimes are below the construction floor. Candidate law patch: use the floor-sized policy in these runtimes. Product follow-up: a rejected worker admission with no page must surface a terminal fault page, not spin silently (open product bug, needs a JSON law). |
| retained_operation_continues... | 100000 turns, all (runnable, not contended, produced) | Same family as above: the operation is runnable and produces, but never terminal. Likely the same rejected-admission spin. |
| a_status_only_host_call... | `0:mounted 1408:AwaitingAck:presented=true` after 89 continuations | D2 carried the owed ack, but a second page is minted after the ack. The law should loop ack-and-drain until no slot is live; the product is correct (`AwaitingAck` with page presented is by design not runnable). Law stale. |
| app_close_step_drains... | ladder parked before its segmented-download rung, left 0 | Rung quotes release 0 under a sub-chunk grant (E/F hypothesis, unconfirmed). Product candidate: `covering_close_grant` also for this rung. |
| child_root_maintenance... | turn 41 stage 4 Progress{copied_items:1, copied_bytes:1472}, registry empty | Product: the lying owner's lie is consumed on a path that does not check the terminal witness. Unconfirmed. |
| keyed_fixture_no_state_disposers... | panic in transient owner publication `original transient issuer close remains` | Product close ladder leaves the transient issuer; the law reaches it only after C. Needs the close driver to use the covering grant (as in B) in the transient path. |
| microsecond_registered..., retained_latest_wins_registered... | test host line 101: snapshot left Number(13) differs from expected | The loan helper fixed the dispatch error; the observed document value 13 differs from the law's expected number. Dump `expected` next; likely a stale expected value after the lazy-lease change. |
| mounted_owned_child... (H) | existing child edit requires its retained original command authority | Law stale: the hand-built bare `Emit` lacks the `OriginalChildEditorCommandAuthority` stamp; use `OwnedChildEmit::authority().stamp()`. |
| shared_retained_command_checkpoint... | work checkpoint after one custom cursor step | The `retained-command-job` change (a Pending step that moves nothing is classed waiting and skips `checkpoint_due()`) removes the checkpoint after one step. Law stale unless the step moves state; dump the first checkpoint bytes. |
| typed_operation_ingress_pre_admits... | `terminal fault page` expect at test host line 243 | The wait loop is exhausted without a result page; same rejected-admission family. |

### Held patches (apply after "rebuild done")
1. Law patch: raise the `maximum_items: 1` runtimes of `a_many_mutation`, `concurrent_typed_operations`, `retained_operation_continues` to `original_construction_floor_items()`, then rerun to see which still spin.
2. Product patch (needs a JSON law): worker admission refusal with no page must mint a terminal fault page instead of silent spin; locate via the `typed-operation silent` trace in `🔁️stall-witness-and-unit-advance`.
3. D1 JSON law: a retiring operation releases its latest-wins scope token on publication units alone (registry map length 0, token strong count 1).
4. Law patches for status-only (loop ack-and-drain), batching (compare after floor), mounted-owned-child (stamped authority), checkpoint (moving step).

Logs: `🗑️generated/run3.txt`, `run4.txt`, `run5.txt` (delete at ticket close).

## Runs 6 to 9 (after the first rebuild): worker-admission root cause

State: 30 passed, 13 failed, identical to run 5 in runs 6 and 9. D1 was in the last build; no further product edit is landed. Frozen again since the second rebuild.

### Worker admission refusal (a_many_mutation, concurrent_typed_operations, retained_operation_continues, typed_operation_ingress_pre_admits)
Measured with a temporary eprintln in `drive_worker_step` (removed, `full-operation/🦀️.rs` is back to its pre-print text, grep DBGADM = 0). On the first admitted compositeEdit ops:
- `admission_phases = ("authority","source")`, not cancelled, not yielding.
- The grant the admission step sees is `maximum_items: 1`, capacity 16 MiB, copy 1 MiB, although the turn's own grant is 30 items. So the admission turn is narrowed to one item by its demand quote, and `RefusedWorkerSource::admission_demands()` quotes `{copy 0, capacity 44304, release 0, depth 1}` (no item count).
- Stage 1 (`authority`) of `WorkerJobSessionAdmission::advance` (in `🧰️framework/🔨️modules/🧵️job/👷️worker/🚪️session-admission/🦀️.rs`, line 54) then returns with no progress and no fuel spent, 400107 times. `drive_worker_step` classes that as `worker:admission-refused` and parks via `note_awaiting_input`, so the operation neither completes nor faults.
- Conclusion: PRODUCT bug, not a law bug. Either the demand quote under-funds the authority stage (it needs more than one item per step), or the stage must raise a terminal fault when it can never be funded. Raising the runtimes' `maximum_items` to `original_construction_floor_items()` did NOT change the result (my three law edits at continuation file lines 71 and 243, retained-operation file line 67 are harmless but ineffective; keep or revert).

Held patch (apply after "rebuild done", not verified):
1. Read `OriginalWorkerJobAdmission::advance` / `take_ready` in `🧵️job/👷️worker/🎟️authority/🚪️admission/🦀️.rs` and find the item need of one authority step. Make `RefusedWorkerSource::admission_demands()` (`🔌️plugin/👷️job/🚪️session/🦀️.rs` line 17) quote it, or have `admit_pending` return a terminal fault (not `Ok(false)`) when `enter()` fails for a grant that can never fund the stage.
2. In `drive_worker_step` (line 473) a no-progress turn with an empty session must not park forever: after N such turns set `terminal_fault` (`interactive-job.admission-capacity`) and `cancellation_lease.cancel()` as the existing terminal branch does.
3. JSON law for it: dispatch one compositeEdit under a policy whose admission step is unfundable; the operation must reach a terminal fault page within the caller bound.

### Other laws (unchanged verdicts)
Batching, status-only, mounted-owned-child and checkpoint are law-stale as in the section above. Close ladder (E/F), child-root maintenance, transient issuer close (`🫧️transient/…/🧵️publication/🦀️.rs:434`) and the value-13 laws remain unconfirmed product or law questions; each needs one diagnostic run after the rebuild.

### D1 JSON law (held)
Add under `🧪️tests/🔬️app-typed-command-full-operation/📌️document-cancellation-and-latest-wins-keys/`: a retiring operation whose finished claim pins its latest-wins scope token releases it on publication units alone (registry map length 0, token strong count 1).

Logs `🗑️generated/run6.txt` to `run9.txt` plus run7 and run8 are tool output; delete at ticket close.

## Root fix design: worker admission that makes no progress (held, apply after "rebuild done")

P = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

### Where 30 items become 1 (static finding)
`P/🏛️ownership/⚠️failure/🦀️.rs:44`, `original_lifecycle_grant`: `maximum_items: remaining.maximum_items.min(loan.maximum_items).min(1)`. Every `original_lifecycle_step` runs on a grant narrowed to exactly one item, by design: one lifecycle step is one funded original event. `plugin_grant_funds` checks the quote against that one-item grant (the items axis is the constant 1, `plugin_grant_demand_text`), so the quote can never ask for more than one item. Consequence: any admission sub-step that needs more than one event per turn, or that returns `Ok(false)` without posting an event, is quoted as fundable and then makes zero progress. The narrowing is therefore NOT the bug; the bug is that nothing detects a funded, non-yielding, zero-progress admission turn. Do not widen the `.min(1)`: it is what keeps every step a single receipt.

Static trace of the silent step (measured phases `("authority","source")`, grant 1 item / 16 MiB / 1 MiB, quote `{capacity 44304, depth 1}`, not cancelled, not yielding):
- `RefusedWorkerSource::admit_pending` -> `prepare_pending_params` passed (binding and params set), so `mounted.advance` runs stage 1.
- Stage 1 -> `OriginalWorkerJobAdmission::advance` -> `self.prepared.admit_step(cx)` (`🧰️framework/🔨️modules/🧵️job/📬️outcome/👷️worker/🦀️.rs:25`). That function has five bare `return Ok(false)` exits with no event and no gate note: `has_pending_return()`, grant zero/yield/cancel, `!origin.admit(cx)?`, and the fault-builder sub-steps. A turn that takes one of them posts nothing, so `after==before` and fuel is unchanged, which is exactly the `worker:admission-refused` signature. The most likely one is `has_pending_return()` (a page return that nobody funds), but this is unproven.

### Step 0 (diagnostic, one run, then revert)
In `admit_step` (file above) prefix each of the five `return Ok(false)` with `eprintln!("ADMSTEP <n>");` n=1..5, run `concurrent_typed_operations_hand` with `SEMIO_RUNTIME_DIAGNOSTICS=1`, read which n repeats, then remove the prints. That identifies the quote that must grow (items cannot: use a quoted copy/capacity/depth axis or a pre-step that drains the pending return).

### P1 Product: a funded zero-progress admission faults after a bound
File `P/🧵️retained-command/🔄️full-operation/🦀️.rs` (not one of the three files the other agent owns).

1. Struct field, after `pub session_rejected: ...RefusedWorkerSource<...>,` (line 253) add `pub admission_stalls: u32,`. Add `admission_stalls: 0,` next to `session_rejected: None,` in every literal: `P/🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs:236`, `P/🧪️tests/♻️publication-retirement-authority/🦀️.rs:800`, the `📥️emission/🦀️.rs` sites (lines 13 and 30), `P/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction…` and the four literals in `P/🧪️tests/🔬️app-typed-command-full-operation/…` (`📌️document-cancellation…`, `🚫️cancellation-publication-boundaries`, three in `⚖️slot-and-publication-fairness`) and `🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/📦️driver`. `cargo check` lists any missed one.
2. Constant above the impl: `const ADMISSION_STALL_TURNS: u32 = 8;`.
3. Replace in `drive_worker_step` (line 473) exactly
```
if self.session.is_none()&&after==before&&cx.fuel_remaining()==fuel{cx.note_silent_gate("worker:admission-refused",None);semio_framework_job::StepContext::note_awaiting_input();}
```
with
```
if self.session.is_none()&&after==before&&cx.fuel_remaining()==fuel{cx.note_silent_gate("worker:admission-refused",None);self.admission_stalls=self.admission_stalls.saturating_add(1);if self.admission_stalls>=ADMISSION_STALL_TURNS{self.terminal_fault.get_or_insert_with(||ArtifactBoundedToolFault::from_fault(&Fault::new(FaultOrigin::Framework,FaultCode::new("interactive-job.admission-stalled"),"typed operation worker admission made no progress on a funded turn")));if let Some(lease)=self.cancellation_lease.as_ref(){lease.cancel();}}else{semio_framework_job::StepContext::note_awaiting_input();}}else{self.admission_stalls=0;}
```
Effect: the next turn sees `cx.is_cancelled()`, skips the admission branch, retires the refused source through the existing close rung, reaches the existing `terminal_is_empty` branch (drops the source, `stage=Publishing`) and mints the fault page. The existing terminal branch only sets `interactive-job.admission-capacity` when `!user_cancel_requested`; `get_or_insert_with` keeps the stalled code. Eight turns bounds the spin (the live app showed about 200).

### P2 Product: quote the real next admission step (after Step 0)
Once Step 0 names the exit, extend `RefusedWorkerSource::admission_demands` (`P/👷️job/🚪️session/🦀️.rs:17`) so it quotes the axis that exit lacks (capacity or copy, never items), derived from `self.mounted.phase()` and the batch phase. P1 is the safety net; P2 makes the stage fundable whenever the turn can afford it. If Step 0 shows `has_pending_return()`, the fix is instead to drain that return before `admit_step` (a funded `retire` call), not a bigger quote.

### P3 JSON law for P1 (language-agnostic)
New fixture `P/🧪️tests/🔬️app-typed-command-full-operation/🧫️fixtures/🚧️admission-stall/🔣️.json`:
```
{"law":"a funded worker admission turn that posts no event faults the operation after the bound","stallTurns":8,"fault":{"origin":"framework","code":"interactive-job.admission-stalled"},"expect":{"resultPage":"fault","slotReleased":true,"liveOperations":0,"silentSpinTurnsMax":8}}
```
Rust law in `P/🧪️tests/🔬️app-typed-command-full-operation/🧾️source-rejection-anchors-and-host-lane/🦀️.rs` (`#[test] fn a_zero_progress_admission_faults_after_the_stall_bound`): read the fixture with `include_str!`, drive `concurrent_typed_operations` setup (4 compositeEdit ops, same runtime) with an admission forced silent (until P2, the unmodified product already is), loop `plugin_continue_typed_operations` and assert each op reaches a result page whose fault code equals `fault.code` within `stallTurns + 8` turns, `liveOperations == 0`. Third-party cross-check per CLAUDE.md: decode the page body with `serde_json` and compare the code string independently. The existing laws `concurrent_typed_operations…`, `a_many_mutation…`, `typed_operation_ingress_pre_admits…` then fail with a precise fault instead of a spin until P2 lands, and pass after P2.

### P4 D1 JSON law
Fixture `🧫️fixtures/🗝️latest-wins-scope-release/🔣️.json`: `{"law":"a retiring operation releases its latest-wins scope token on publication units alone","maintenanceTurns":0,"expect":{"registryEntries":0,"scopeTokenStrong":1,"stage":"Done"}}`, test in `📌️document-cancellation-and-latest-wins-keys/🦀️.rs` that drives a retiring operation with only `advance_typed_operation_publication_one` and reads `tools.latest_wins_keys` length and `Arc::strong_count` of the scope token.

### P5 Reverts and verification
- Revert `maximum_items: original_construction_floor_items(),` back to `maximum_items: 1,` at continuation file lines 71 and 243 and retained-operation file line 67 (`🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/…`); they changed nothing.
- Verify: `cargo check` for `semio-plugin` and the three packages holding the edited test files, then `plugin_builder_contract_tests_3` (target: the four admission laws move from spin to pass or to the precise fault), `-p semio-plugin-tests-03-2`, `semio-plugin-reactor-turn`, mounted-owner tests, and the new P3 and P4 laws.

## Coordinator revision of the plan (supersedes P1 as written above)

Order after "rebuild done": Step 0, then P2 at the exit that fires, then P3, P4, P5.

P1's turn-count cap is DROPPED. A legitimate wait (for example a pending return that drains in a later turn, or a flow-eval operation in the browser) must never be faulted, so `admission_stalls`, `ADMISSION_STALL_TURNS`, the struct-literal churn and the `interactive-job.admission-stalled` code are not applied.

Replacement for the fault rule (P1b): fault only when the stage is provably unfundable, never by counting turns.
- Predicate: the admission quote `RefusedWorkerSource::admission_demands()` (and, after P2, the quote of the exit that fires) exceeds the policy maximum on any axis, i.e. `plugin_grant_shortfall(quote, policy_max)` is `Some` where `policy_max` is the mounted policy's close grant (`mounted_policy.close`), not the per-turn remaining grant. A quote that fits the policy but not this turn's remaining grant is a wait; a quote beyond the policy maximum can never be funded by any turn.
- Placement: in `drive_worker_step` before `rejected.admit_pending(...)`, compute the quote once per turn (it is a pure function of phase) and, when `plugin_grant_shortfall(quote, self.mounted_policy.close)` is `Some`, take the existing terminal path: `terminal_fault` = `interactive-job.admission-capacity` (existing code, message names the unfundable axis from `plugin_grant_demand_text`), `cancellation_lease.cancel()`. No new field, no counter.
- The `worker:admission-refused` silent gate stays a diagnostic only; `note_awaiting_input` stays for legitimate waits.
- P3 JSON law becomes: a fixture with `{"policyMaxCapacityBytes": <below birth_capacity_bytes>, "expect": terminal fault page code "interactive-job.admission-capacity"}` plus a second row `{"policyMaxCapacityBytes": <at or above>, "expect": operation completes}` so the law also proves a funded wait is never faulted.
- P2 stays the root fix: make the exit that Step 0 names fundable (quote the missing axis, or drain the pending return before `admit_step`), so the four admission laws pass rather than fault.

## Step 0 result and run 13 (after "rebuild done" at 03:18)

Step 0 measured (temporary prints in `admit_step`, `OriginalWorkerJobAdmission::advance`, `WorkerJobSessionAdmission::advance`, all removed again): the silent exit is NOT in the admission stages' own guards. `OriginalWorkerPageReservation::admit_step` reaches the builder turn ("B8 turn posted") and the turn posts no progress 800k times. The builder turn is `reserve_page`, whose guard `cx.payload_page_granted()` (`🧵️job/📬️outcome/📦️builder/🦀️.rs:85`) returns zero progress once the first call of a lent turn granted the page (`grant_payload_page`, `⏱️context/🦀️.rs:210`). The flag is cleared only by `renew_turn` / `renew_payload_page_grant` (production: the maintenance ladder, `🪜️maintenance-ladder/🦀️.rs:121`, and each host turn).

Verdict: the three admission laws were LAW-stale, not product-wrong. They looped `plugin_continue_typed_operations` on ONE lent context without renewing it, so exactly one page grant existed for the whole 400k-unit loop. Fix applied: each loop iteration of `concurrent_typed_operations…`, `a_many_mutation…` and `retained_operation_continues…` now starts with `fixture_renew_turn(cx, OriginalFixtureCaller::turn_fuel(), cx.original_turn_ceiling().0)` (the same renewal `retire_destroyed_app` uses). The three ineffective `maximum_items: floor` edits were reverted to `1`. Consequence for the plan: P1b and P2 as designed are NOT needed for these laws; the 1-item narrowing and the admission quote are correct. The browser spin (same gate about 200 times) is a separate question: a real host renews per turn, so it needs its own diagnosis (payload ledger `reserve_original` refusal against `JOB_PAYLOAD_PROCESS_BYTES`, or a host that never renews between units). P1b stays an optional hardening, not applied.

Run 13: 31 passed, 12 failed (was 30/13). `concurrent_typed_operations…` now passes. New residuals on the renewed laws:
- `a_many_mutation…`: the product's stall detector fires: `typed operation 'compositeEdit' advanced 4096 publication units without moving its ladder: waiting on the store owner refused the granted page (copy bytes, capacity bytes, depth) [1047552, 167772…`. A real product question: a 4400-mutation publication under a 1-item runtime hits the owner's page refusal; needs the store owner's demand vs grant read.
- `retained_operation_continues…`: now 41 turns for a 3-receipt operation (ceiling 4), so it advances but paces one unit per turn; same family.
Unchanged: batching, status-only, close-ladder, child-root, transient issuer, value-13 pair, mounted-owned-child, checkpoint, ingress-pre-admits (terminal fault page wait).
Not done: D1 JSON law (P4), P3 law.

## Priority 1 so far: a_many_mutation (held at the second freeze)
Trace (run 14, diagnostics): op 'compositeEdit' sits in Retiring with `retire_blocker=its pending artifact publication`; the store returns `Blocked`, which the unit reports as "refused the granted page [copy 1047552, capacity 16777216, depth 4096]". The same op's maintenance ladder `last_exit` is "lifecycle step made no progress demand=RetirementDemand{release_bytes: 6723200, depth: 4} grant={release 1048576, ...}" (stage `maintenance.store-replacement.quote`). So an indivisible 6.4 MiB release (replaced 4400-mutation snapshot) is quoted against the 1 MiB policy release maximum. Suspect: a product demand-vs-grant bug, the same class as the close rung fixed with `covering_close_grant`. Experiment (reverted, unverified win): raising the publication `turn_ceiling.maximum_release_bytes` to the caller ceiling at `📬️typed-operation-unit/🦀️.rs` (`turn_ceiling = original_plugin_turn_grant(preparation, caller)`) did NOT change the outcome, so the unfundable quote is not the store batch ceiling but the maintenance-ladder lifecycle step. Next: give that ladder step (`🪜️maintenance-ladder`, the `store-replacement.quote` stage) a covering grant (`semio_plugin_mounted_owner::covering_close_grant(loan, baseline, demand, ceiling)` with ceiling = `cx.retained_grant()`) exactly as `mounted_owner_close_step` does, then JSON law: an indivisible release demand above the policy maximum but within the caller ceiling is funded.

## a_many_mutation, second freeze (07:12 to now): findings, all product experiments reverted
Both experiments failed to move the law and were reverted: (1) covering grant for the typed-operation retirement step (`♻️retirement/🦀️.rs`, quote release 6.7 MiB vs 1 MiB policy), (2) folding `digest_witness()` into `publication_witness`. Measured facts: the stall fires with `PublicationWait have=[1047552,16777216,4096]` (the `Blocked`-without-digest-witness arm), and the store's own diagnostic reports `batch publication blocked: phase=PreflightingCommit site=None body=101 grant={items 52, copy 101, ...} ceiling={items 64, copy 1047552}`. `site=None` means the `Blocked` did not come from `blocked_here()`: candidates are bundle `🏪️store/⚙️engine/🧳️bundle/🦀️.rs` line 226 (`items > grant.maximum_items && items <= turn_ceiling.maximum_items` => Blocked) and line 287 (digest step ran, ownership delta zero => Blocked). Next step after the freeze: a print at those two sites (the run 18 attempt was reverted before reading) to decide between an item-floor mismatch (grant 52 items vs a minimum above it) and an ownership-less digest step that must count as ladder movement. The law drives `TypedOperationGrant::UNIT` (copy 101 bytes per unit), so a throughput reading is also possible.

### Run 18 result (prints were compiled in; since reverted)
`BLK226` never fired. `BLK287` fired: the commit-preflight digest step ADVANCES with a zero ownership receipt, under body grants of copy 76 bytes, then copy 0 bytes (items 52 and 41). So the stall is a throughput/accounting gap, not an item-floor mismatch: the digest cursor moves a window of a few bytes per unit (the law drives `TypedOperationGrant::UNIT`), the store reports it as `Blocked` (no ownership progress), and the plugin's stall frontier (`publication_witness`: stage, flags, `publication_progress`) never sees it, so after 4096 units the operation is faulted although the ladder is moving. Folding `digest_witness()` into the frontier did not help, so `NativeBatchDigest::witness()` (`🏪️store/🧩️composition/📬️publication/🤝️group/🔏️digest/🦀️.rs:83`) is constant while the cursor advances.
Held fix (apply after "rebuild done"): (1) make the witness include the cursor position: `original.witness()` of `ArtifactCanonicalEditSealCursor` must expose the digested byte offset, or add it as the third word; (2) then re-add the digest word to `publication_witness` (stall-witness file, patch in the previous section); (3) JSON law: a digest advanced in 76-byte windows over a 6.7 MiB edit must not be stalled-faulted, and a digest whose witness is unchanged for 4096 units must be. Also consider the grant starvation itself (copy 0 body grants): `body_grant.maximum_copy_bytes = funded.copy - capture` can reach zero; a zero-copy digest window makes no progress at all and should be quoted as unfunded, not advanced.

## a_many_mutation after "rebuild done" 09:53 (third freeze)
Kept (natively verified): `ArtifactCanonicalEditSealCursor::witness()` (`🧰️framework/🔨️modules/📡️replication/🚪️io/📝️text/🧵️canonical/🔏️seal/🦀️.rs`) now folds the cursor (hashed, counted, header, page offset) into its first word; law `no_long_run_of_advancing_seal_turns_leaves_the_cursor_witness_unchanged` in `🧪️tests/📄️paged-digest/🦀️.rs` with `🧪️tests/🧫️fixtures/🔭️witness.json` (maximumUnchangedRun 32; measured longest run 21 for 9, 700 and 3000 element edits; without the change the same law failed with 28 unchanged advancing turns). Run it with `repo cargo --store=shared --configuration=prototype -- test --manifest-path <replication Cargo.toml> --test paged_seal_digest` (the package is not a workspace member, so `-p` and `repo test-file` do not work).
Reverted (unverified): folding `digest_witness()` into `publication_witness`. It did not change `a_many_mutation`: run 23 (print in the plugin's refused-page arm) shows the final stuck state is kind=artifact, `publication_progress=187288` (so the ladder DID move 187k times before), with a FULL grant (items 64, copy 1047552, capacity 16777216, release 1048576): the store answers `Blocked` with no digest owner under the entire policy grant. Run 24 (store diagnostics) printed only the first block: `phase=PreflightingCommit site=None body=76 grant{items 52, copy 76}` (the digest crawling at 76 bytes), nothing for the late state because the store's dedup key is unchanged.
Still needed: the store's `Blocked` site for the late state. Print without dedup (remove the `last.get()!=Some(key)` filter in `bundle/🦀️.rs:102`) for the last 3 blocks, run `a_many_mutation_publication` alone with `SEMIO_RUNTIME_DIAGNOSTICS=1`, and read phase, site line and minimum items. Suspect: the Publishing phase's displaced-snapshot retirement quoting release 6.7 MiB above the 1 MiB policy release (seen earlier in the retiring lifecycle step); the fix then is a covering grant at that store site using the turn ceiling, with a JSON law.

### Static read of the late `Blocked` (fourth freeze, read-only)
The late state (kind=artifact, ladder moved 187288 times, FULL policy grant, no digest owner, store dedup key unchanged) is in the `Publishing` phase, which for an outbound publication with an original message admission delegates to `advance_original_commit` (`🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/📬️commit/🦀️.rs`). Its `Blocked` returns are plain `Ok(ArtifactStoreOneItemAdvance::Blocked)` (not `blocked_here()`), which is why the store's own diagnostic shows `site=None`. Four candidates there: line 10 (commit metadata copy, `size_of::<BatchCommitMetadata>()`), line 13 (`BatchCommitMetadataStep::Blocked`), line 22 (copy demand `size_of::<Edit<M>>() + size_of::<BatchCommitMetadata>() + pending report retirement + 8*usize + outbox append copy + seed commit copy + diagnostic transfer`, plus release >= `size_of::<Edit<M>>()` and depth), line 24 (`lane_insert.commit_ready(lanes, lane_grant)` with `lane_grant.copy = grant.copy - copy`). With the full 1 MiB copy grant lines 10 and 22 are fundable by size, so the likely ones are line 13 (metadata step) and line 24 (lane commit readiness, which can depend on the number of applied edits: 4400 mutations).
Needed after "rebuild done": one run with an eprintln at each of those four returns (first 3 hits each) plus the `commit_ready`/metadata-step inputs, then fix the demand/quote or the readiness condition at the one that fires, with a JSON law next to its owner. No source edit now.
