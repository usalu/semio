# durable4 report

Package `semio-os-store-durable-group-tests` (`--lib`). Before: 35 passed, 12 failed. After: 46 passed, 1 failed.

## Root causes (per failure)

1. 10 x `original work requires its original caller loan`. Call site: the test harness helper `receive_turn` (`🔬️unit/🧰️group-outcome-and-store-fixtures/🦀️.rs`) built a `FixtureStoreReceiving` and called `receive` (no original Work loan, no turn capacity). Every test that drives the assembly, coordinator or host through `receive_turn(...)` reached `OriginalWork::prepare_for_action` with `recipient == None`. Production passes a loan; the product check is correct. Fix in the harness: the helper is now `receive_work_turn` (`receive_with_work` + `admit_turn_capacity`), the duplicate `receive_turn` is removed and its 28 call sites renamed.
2. `durable_binding_plans_...` / `prepared retirement requires its borrowed producer`. Product defect, production shares it. `BindingAuthorityTurn::retire_originals_step` (`store/⚙️engine/🗄️stage/📥️lifted/🗄️durable-group/🧵️binding/🦀️.rs`) closed the `original_retirement` owner (an `ArtifactStorePreparedRetirement`, a reply-only owner) with `close_step`, which is the unconditional refusal of reply-only owners. Reply-only owners must be driven through `semio_framework_value::close_owner` (resident reply stash). Fixed in the product by calling `close_owner`. The failing test is the focused pin: it drives the whole retire ladder (`retire_originals_step` over `4_000_000` turns) and now passes.
3. `assembly Store admission retains its original receiving refusal`. Underlying refusal now exposed: `DurableOwnedThreeStoreMapAssemblyV1::original_admission_refusal()` (new, `🧱️map-assembly-open-and-recovery-steps/🦀️.rs`, outside `admit_member_store!`) returns the stored `intake_failure` of the parent, drawing or value admission. The drain helper prints it. Real reason: `drawing: NativeReceivingEffectFailure { child: Some(InvalidValue "batched publication original generation or revision is stale") ...}`, i.e. the stale-member rejection the test provokes on purpose. This is a product gap and was NOT fixed (see "Remaining").

## Further layers uncovered after fix 1 (harness defects, all fixed in the fake journal fixtures)

- `journal sink has no funded birth`: `FakeJournalSink` implemented only the legacy `begin_commit`. The retained commit path (`birth_demand` / `birth_work` / `begin_commit_retained`) is what the coordinator calls; the product sink `ArtifactDurableGroupJournalSinkV1` implements them. Added the three methods to the fake (same demand shape, cancellation bytes 0).
- `journal cancellation has no funded physical quote` and `journal close start has no funded physical quote`: `FakeJournalCommit` lacked `cancel_demand`/`cancel_work`/`cancel_retained` and `begin_close_demand`/`begin_close_work`/`begin_close_retained`. Added, mirroring the product commit.
- `durable_store_group_journal_commit_flips_...`: two stale expectations of the pre-retained-birth model. (a) The insufficient-grant step used `decision_bytes - 1`; the retained birth moves the pack, so the physical quote is the birth copy demand. It now uses `birth_demand().physical().copy_bytes - 1` (blocked) and `birth_copy_bytes` (admitted). (b) The admitted step reports a birth receipt, so the result is `DiagnosticProgress(Journal, receipt)` with `receipt.copied_bytes == birth_copy_bytes`. Also `assert_erased_snapshot_authority` closed the erased group read with `poll_turn!(.., close_step, ..)` outside an original invocation; it now closes through `close_owner` inside `receive_work_turn` + `with_effect` (same reply-only protocol as production).

## Remaining failure (1)

`durable_map_three_store_assembly_late_member_rejection_closes_prior_publications_before_owner_handoff`: the test expects the terminal assembly to carry `DurableOwnedThreeStoreMapAssemblyFailureV1::Admission { role, .. }`. The product never constructs that variant: on a stale member admission `admit_member_store!` stores the failure in `intake_failure`, sets `intake_refused` and returns the sticky `Err` instead of calling `self.fail(Admission { role, reason })` and continuing the cleanup ladder. Fix (not applied, `admit_member_store!` is off limits): in the `Err(failure)` arm, build `reason` from the failure (the same text now exposed by `original_admission_refusal`), call `self.fail(Admission { role: <parent|drawing|value role>, reason })`, and return the cleanup progress. Then the drain helper reaches `Terminal` and the owners carry the expected failure.

## Gates

1. `semio-os-store-durable-group-tests --lib`: 46 passed, 1 failed (the one above).
2. Work-action contract crate (`semio-framework-value-control-contract`): 44/44 (plus 3, 9 in its integration targets, all ok).
3. `semio-plugin-instance-typed-ops`: 11/11.
4. 2D unit lib: 119 passed, 1 failed (`original_node_emission_publishes_and_undoes_with_exact_receipts`, the known one).
5. 3D `editor-gestures`: 51/51 (rerun as g-3d2 after the coordinator killed the first wrapper; durable4-gates.sh keeps the old flock ordering and should not be reused).

## Files changed

- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🗄️stage/📥️lifted/🗄️durable-group/🧵️binding/🦀️.rs` (product: `close_owner` for the prepared retirement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧱️map-assembly-open-and-recovery-steps/🦀️.rs` (product: `original_admission_refusal`)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🔬️unit/🧰️group-outcome-and-store-fixtures/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🔬️unit/📔️fake-journal-and-map-assembly-fixtures/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🔬️unit/🧾️journal-commit-cancellation-and-stage-error-laws/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🔬️unit/*/🦀️.rs` (call-site rename `receive_turn` to `receive_work_turn`: map-assembly-and-decision-laws, journal-commit-cancellation-and-stage-error-laws, map-host-slot-foreign-anchor-and-carrier-laws)
- `durable4-gates.sh` (ticket input script for gates 2 to 5)
- this report

`admit_member_store!` untouched. Logs under `🗑️generated/durable4/` are tool output; delete when the ticket closes.
