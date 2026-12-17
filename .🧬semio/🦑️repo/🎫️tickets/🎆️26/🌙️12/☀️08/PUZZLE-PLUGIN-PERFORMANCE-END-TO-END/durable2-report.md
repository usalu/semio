# durable2 report

Package `semio-os-store-durable-group-tests` (`--lib`). Before: 30 passed, 16 failed. After: 32 passed, 15 failed (the new unit test passes, `long_local_history_steps_...` passes).

## Task 1: cost accounting (fixed)

The 16 bytes are not a `Box<dyn>` header. Root cause: `AuthoringWallet::run_invoked` (used by `run_settled`) widens the effect grant by the reply handoff (`invocation_extent`, +96 copy bytes: 4096 becomes 4192) and `invoke_original(effect, None, ..)` hands that widened effect to the operation. `StoreOwners::maintenance_retirements_step` derives its body from `effect.grant().maximum_copy_bytes`, so the queue quoted and spent against body 4192 (quote 4112, receipt 4112, internally consistent) while the Store's public quote for `copy = 4096` is 4096. The receipt (4112) therefore exceeded both the quote and the caller grant. Instrumented evidence: `demand=4112 owner_q=4112 step=4112 grant.maximum_copy_bytes=4192`.

Fix (at the source, no change to the shared framework): the cold wrappers narrow the effect back to the caller's own grant with `outer.reborrow(grant, WORK)` (the pattern already used in tests), so quote == receipt bound.
- `store/⚙️engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close/🦀️.rs`: `maintenance_retirements_step_resident` and `close_owned_step_resident` (the same defect; the long-history test also failed at `close_test_store` with `last.progress().fits(turn)` after the first fix).
- Pin: `🧪️tests/🧪️deferred-reprojection/🦀️.rs`: `settle` now asserts `receipt.copied_bytes <= quote.copy_bytes` per step, plus new focused test `a_cold_maintenance_step_receipt_never_exceeds_its_store_quote` (quote, step, assert, until the queue drains).
- Not touched but related: `framework value .../🎟️authoring/🦀️.rs` `run_with` passes `narrow = None` although the doc of `invocation_extent` says the operation sees only the caller's own extent. A framework-level fix (narrow by default) would remove the need for per-caller `reborrow`; left to the framework owner (other `run_invoked` callers rely on the widened extent).

## Task 2: binding authority refusal

Exposed: `BindingAuthorityTurn::original_refusal()` (`store/⚙️engine/🗄️stage/📥️lifted/🗄️durable-group/🧵️binding/🦀️.rs`) now builds the sticky error with the debug form of the stored first failure (or the retained child outcome failure), so the error reads `binding authority retains its original receiving refusal: NativeReceivingEffectFailure { child: Some(InvariantViolated "transfer requires an empty output, a transfer-ready frame and a binding matching the effect") ... }`.

Real reason (documented, not fixed; needs an owner decision between fixture and framework):
- `NativeReceivingEffect::transfer_into` at `framework value/🛬️decode/🏭️construction/📦️effect/🧳️frame/🦀️.rs:705` refuses because `binding.matches_effect(effect)` is false. Measured: `output` empty, `transfer_ready=true`, binding present, Source identical (`issuer 557, dispatch 1`), but `same_work == false`: the transfer turn's effect carries a different Work scope or issuer than the one the frame recorded (`🎟️control/🧬️contract/🎟️work-action/🫴️borrow/🦀️.rs:16`, `matches_effect`: scope + issuer + source).
- The failing call is the metadata `action == 2` transfer in `BindingAuthorityTurn::advance` (binding `🦀️.rs` around line 66, `effect.transfer_into(outcome, loan, ..)`), at binding step 14.
- The fixture opens a fresh Work per receive turn (`receive_work_turn` / `FixtureStoreReceiving`), but the frame keeps its first turn's Work binding. The doc of `follow_between_actions` (same file, line 18) says each host turn opens its own Work scope and issuer and a resident holder between actions re-binds. Two possible roots: (a) the fixture must keep ONE resident Work owner across the turns of a binding ladder; (b) `transfer_into` should use `admits_between_actions`/`follow_between_actions` like other holders. Not small and not clearly local to this area, so not changed.

## Files changed
- `store/⚙️engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close/🦀️.rs`
- `store/⚙️engine/🗄️stage/📥️lifted/🗄️durable-group/🧵️binding/🦀️.rs`
- `store/🧪️tests/🧪️deferred-reprojection/🦀️.rs`
- this report

Temporary diagnostics in `framework value` (`close_owner`, frame `transfer_into`) and the displaced queue were reverted; no `DBG` strings remain. `admit_member_store!` untouched.
