# Plugin companion tests red triage, 2026-12-09

Today's framework changes (receiving impossible-need refusal, note_blocked, ClockStride::nested, seed identity tokens, no-op commit refusal, reference_picker_item) were checked against every failure analysed below. None is the cause. The earlier bisect in `plugin-tests-composed-commit-2026-12-09.md` stands, and the three 09-2 failures were reproduced and fixed without touching production code.

## semio-plugin-tests-09-2 (now 80 of 81 green)

| test | cause | fix | status |
|---|---|---|---|
| `copy_emits_clipboard_write_effect_with_no_operations` | Obsolete expectation. The test read `requested_effects` only from `settle_reserved`. The clipboard effect is now handed over by the typed-operation settlement receipt (`settle_registered_typed_operation`), which `reserved_action` merges, so the sibling `cut` test passes. FEM copy/paste goes through that same receipt path, so it is not a production bug. | Test: after `settle_reserved`, settle the typed operation and extend `requested_effects` with `receipt.effects` (file `member-owners-media-edge-and-clipboard/🦀️.rs`). | green |
| `a_composed_document_crosses_a_media_edge_with_its_children` | Obsolete driving. The test called one `maintenance_step` per `poll_document_archive_load`. The archive stall policy faults a load after 64 consecutive polls whose `completed` is unchanged. While one history edit decodes (HydrateParent / DecodeForward) `completed` stays at 7/10 for many ladder units, so the stall fired and cancelled the replacement. The replacement then sat in `RetiringRejectedMembers` ("rejected-member-retirement-made-no-progress") and the load never reached a terminal state. A host turn pumps the whole rotation per poll. | Test: pump `MAINTENANCE_STAGES` maintenance steps per poll, as a host turn does. | green |
| `peer_roster_saturation_cancel_stale_and_interrupted_close_preserve_exact_authority` | Not resolved. Line 267 asserts the publication is terminal-empty but still present after `drop(alias)`. Raising the bound from 64 to 4096 did not help, so it is not a loop bound. Hypothesis, not verified: one maintenance call now both retires the publication and hands the outcome off and removes it, so the intermediate "terminal-empty, handoff unpaid" state the law quotes can no longer be observed through `app_maintenance_turn`. If that holds, the law needs a redesign that drives the handoff with a controlled grant, which is a design decision. | none (bound change reverted) | open |

## semio-plugin-tests-16

Full lib run: 18 passed, 24 failed (was 25 of 42).

`shared_retained_command_checkpoint_resumes_exact_cursor_and_cancels_with_bounded_close` is still red ("work checkpoint after one custom cursor step"). The origin is not a production bug.
- `admit_original_return_origin` is only true when the Source origin is committed for the current Source turn. `OriginalJobFixtureCaller::turn` paid the origin refresh from a grant of 1 item, so the refresh was never funded.
- I moved the law onto `caller.refreshed_turn_with_decoder(FIXTURE_ORIGIN_POLICY, &mut decoder, ...)`, the pattern used in the framework's own origin unit tests (`refreshed_turn`). The test is still red after that.
- `close_job_origin` still uses the raw `caller.turn`. The refresh may have to move there too. Not re-diagnosed after the last change.

Clusters among the remaining 24 failures, from `o9` of this run (not fixed):
1. Typed-operation slot never released: "left 1 of 64 typed-operation slots live after 512 host continuations" and "producer stalled for 256 turns" for `compositeEdit`. About 8 tests: `a_settled_a_replaced_and_a_cancelled...`, `a_status_only_host_call...`, `an_admitting_host_call...`, `every_admitted_typed_operation_slot...`, `a_many_mutation_publication...`, `concurrent_typed_operations...`, `a_mounted_typed_operation...`, `typed_operation_ingress_pre_admits...`. Likely one root cause in the composite producer or slot release path.
2. `child member does not match its exact admitted identity and ownership` (`admit_child_member` / `prepare_child_member` in `🪆️children/📥️staging/🚪️ingress/🦀️.rs:238`). About 4 tests: `created_children_survive_absorb...`, `declared_child_projection_default...`, `child_root_maintenance_*`, `composite_gesture_produces_one_undo_group...`. The fixture member's artifact id, dialect or owner disagrees with `declared_child_reference`. Not related to the seed identity token note (that is the `NativeSeedTemplate` fn-pointer topic).
3. Registered fixture never reaches terminal-empty ("after 4173 turns, ClosingChildMember"). `keyed_fixture_no_state_disposers...` and others.
4. Others: `app_close_step_drains_at_most_one_segment...` (released bytes under a sub-chunk grant), `a_batching_turn_grant...` (crossing count), `a_host_crossing_outranks...`, `maximum_child_public_dispatch...` (Option::unwrap in the retained-command host), `microsecond_registered_factory_dispatch...`.

## Files changed this pass
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/📎️member-owners-media-edge-and-clipboard/🦀️.rs` (copy receipt merge, maintenance rotation per poll).
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/📍️retained-operation-close-and-checkpoint/🦀️.rs` (refreshed turns with decoder for the three job loops).

## Follow-up (2026-12-10): stall cluster, child identity, checkpoint origin

Not finished. Status is stated per item, with what is measured and what is inferred.

### Typed-operation stall cluster (about 8 tests in tests-16 part-3)
Measured, by temporary probes (removed):
- Layer 1, test policy too small. The tests use a 1-item preparation grant. The producer build (`ResidentConstruction` / `original_construction_step`) needs a loan of several items, so under a 1-item turn it never fits and `drive_typed_operation_worker` correctly reports `interactive-job.producer-unfunded` after 256 turns. This is by design (documented on that function), not a production bug. Production policy (`INTERACTIVE_COMPONENT`) is 64 items.
- Fix applied (tests): in the nine affected laws, `preparation` is now `fixture_mounted_policy().preparation` (maintenance and close stay 1-item). Two laws (`a_settled...`, `a_mounted_typed_operation_never_parks...`) now run on the whole `fixture_mounted_policy()`.
- Layer 2, still red and the real open question. Even on the full production policy the operation builds its producer and is admitted as a worker session in 2 drives. After that every `drive_typed_operation_worker` returns zero progress forever, with stage `Worker`, no failure, no yield, no cancel and no pending producer build (probe: `build=false`). The job never finishes: 1 of 64 typed-operation slots stays live after 512 host continuations.
- Inference, not proven: it is the same cause as the checkpoint item below (a job body on a worker session that never gets its Source return origin for its own turn). The fixtures use one lent long-lived context, which refreshes the origin only once, while production refreshes it every host turn. I could not show it from production code; FEM edits run in the browser, so this looks like a driver gap. Next step: drive these laws through `OriginalFixtureCaller::host_turn` (sync closure, `resolve_ready` for async calls).

### Child identity (4 tests in `child-root-maintenance-and-rates`, `declared_child_projection_default...`)
- Measured: `prepare_child_member` requires the member's `owner` to equal the declared slot owner. The four laws registered members built with `new_bare_test_child` / `new_test_child` (no owner). Production behaviour is intended (the helper `new_owned_bare_test_child` states "as every product path admits a member").
- Not related to seed identity tokens (`NativeSeedTemplate` fn-pointer topic) or to the fn-pointer identity work: the check compares artifact id, dialect and owner only, and the error comes from `plugin_sdk_fault`, not from any fn-pointer comparison.
- Fix applied (tests): the four registrations use `new_owned_bare_test_child(&app, id)`; the import was added to part-3 `🦀️.rs`.
- `declared_child_projection_default_preserves_empty_and_full_literal_references`: obsolete. The trait default of `ArtifactApp::child_restore_projection` now refuses ("an undeclared owner grants no restore authority"). Fix (test fixture): `KeyedTestApp` declares the projection explicitly, like `ComposedParentApp`; `semio-plugin-tests-05-5/Cargo.toml` gained the `semio-framework-composition-admission` path dependency for it.
- After these edits the identity error is gone, but those tests were last run before the `KeyedTestApp` edit and still failed with later errors (`pending cancellation lease`, `lying owner's authority ... left the registry empty`, `child-root-retirement-saturated`). I did not diagnose those.

### `close_job_origin` and the checkpoint law
- Measured: with `refreshed_turn_with_decoder` for the three loops, the job now enters its body (one `Preview`), then returns `Yield` or `Idle` for the remaining 63 turns and never reaches `Checkpoint`. So the earlier "origin never admitted" is fixed; the job then stalls in the same way as the worker sessions above. Cause not found. `close_job_origin` still uses the raw `caller.turn` (not changed, since the failure occurs before closing).

### Peer roster
Unchanged and open (see table above); the hypothesis there is still unverified.

### Files changed in this follow-up
- `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🎟️typed-operation-slots/🦀️.rs`, `.../🛂️continuation-publication-and-host-crossing/🦀️.rs`, `.../🧹️child-root-maintenance-and-rates/🦀️.rs`, `.../🦀️.rs` (import), `.../📍️retained-operation-close-and-checkpoint/🦀️.rs`
- `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🗝️keyed-dispatch-fixtures/🦀️.rs`
- `🧷️companions/🥦️tests-05-5/📦️packages/🦀️rust/Cargo.toml`
- Probe edits in `🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs` were added and removed again (grep for PROBE is empty).

## Follow-up 2 (2026-12-10): production-faithful driving

### Checkpoint law (`shared_retained_command_checkpoint_resumes_exact_cursor_and_cancels_with_bounded_close`)
Measured with temporary probes (all removed):
- Driving the job as production hosts do (`renew_each_turn`, `bind_source_epoch(1)`, `retain_dispatch`, `turn_with_decoder` over the event stock, `acknowledge_return_rows_locally`; helper `host_job_turn` in the test file) shows `origin_current=true` on every turn. So the original "origin never admitted" cause was only the unfunded origin refresh (1-item grant), as fixed earlier; the fixture driver now matches the host.
- The remaining 63 `Idle` turns were not a stall. `drive_step` answers `Pending` while `ArtifactRetainedCommandJob::checkpoint` captures the checkpoint one byte per unit through `ArtifactCommandCheckpointCursor::advance_one` (the checkpoint here is more than 48 bytes). The loop bounds 64 and 96 are therefore obsolete against the bounded incremental capture. Fix (test): both loops are now bounded by 1024 turns, the guard size used elsewhere in the same file. No production change.
- With that the test now gets past the checkpoint and resume loops and fails at a later step: `job.next_close_copy_byte_demand()` quoted in `drive_job_close` (child-grant-and-maintenance-fixtures line 50) answers `retained command input requires its original app-owned retirement authority` (`ArtifactRetainedCommandJob::unadmitted_input`) for a job closed mid-checkpoint. Not diagnosed: either a close-quote path in `close_demands` that reaches `work.next_close_copy_byte_demand()?` without the input authority (possible production gap, only reached because the job now really runs), or a fixture that must hand the authority over. Next step: read `close_demands` line 194 and the `ArtifactCommandWork` close quotes with the fixture `TestRetainedCommandWork`.
- `close_job_origin` still uses the raw `caller.turn`; it is reached only after the failure above.

### Typed-operation cluster
Experiments, all reverted because none changed the outcome (same 6 failures of the `a_*` group, `Worker` stuck with zero progress):
1. `fixture_next_host_turn` before every continuation in `drive_host_call_with_deferred_acks`.
2. `lend_refreshed_context` retaining the one Source dispatch and borrowing contexts for that turn (framework `OriginalJobFixtureCaller`).
Both attempt to model the host more faithfully, neither is enough: the continuation loop would need real `host_turn`s of a caller that is not holding a lent context, i.e. `OriginalFixtureScope` would have to run each continuation on its caller. That is a cross-cutting fixture refactor (hundreds of laws use `scope.cx()`); I did not start it. The earlier observation stands: producer build works on the production policy, then the worker session makes no progress while `pump_one_for_interactive_turn` answers "awaits its next outcome". Given the checkpoint finding above, one thing to try before the refactor is the job-close/quote path rather than origin currency.

### "pending cancellation lease"
Not a child error. It is the `expect("pending cancellation lease")` at `retained-command` test host lines 224 and 288 (`app.tools.latest_wins_commands...lease`), raised by `typed_operation_ingress_pre_admits_the_exact_slot_before_it_mints_an_operation_id` and its latest-wins neighbour: the keyed latest-wins command has no cancellation lease at the moment the law reads it. Same family as the typed-operation cluster (the command never gets past admission under the lent context); not diagnosed separately.

### Files changed in this follow-up
- `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/📍️retained-operation-close-and-checkpoint/🦀️.rs` (host_job_turn, loop bounds 1024)
- Experiments reverted: `🪝️mounts/👥️wp3-owners/🧪️test-hosts/🧵️retained-command/🦀️.rs`, framework `🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️testing/🎟️caller/🦀️.rs`, probe in `🧪️testing/🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs` (net no diff).
