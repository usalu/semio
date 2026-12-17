# durable3 report

## A. transfer_into admits a between-actions successor (fixed)
`NativeReceivingEffect::transfer_into` (frame `🦀️.rs`) used `binding.matches_effect(effect)` (same Work scope and issuer). It now goes through a private `admits_transfer`, which uses `binding.admits_between_actions(effect, false)`, the same rule the other holders use (bounded array, captured field, read registry): the exact lineage, or any effect that carries a Source while no action is pending. A Source-less foreign owner is still refused.
Test: `marker_tests::transfer_admits_a_later_action_of_its_work_lineage_and_refuses_a_foreign_owner` (frame package, 7/7 pass): the first action of a Source dispatch, a later action under a new Source dispatch with a fresh scope and issuer (admitted), and a foreign wallet-owned effect without a Source (refused).
Measured effect: the 14 binding failures at step 14 are gone (see below).

## B. run_with no longer widens the operation's extent (fixed)
`AuthoringWallet::run_with` (`🎟️authoring/🦀️.rs`) passes `Some((grant, maximum_work))` as `narrow` to `invoke_original`; the wallet keeps the widened effect with the reply handoff for itself. The `run_invoked` doc was updated.
- The test `an_exact_reborrow_of_an_invoked_effect...` was renamed `an_invoked_operation_sees_exactly_its_callers_extent_while_the_wallet_keeps_the_handoff`. It now asserts `effect.grant() == wanted` (it asserted `>` before) and that `maximum_work_units() == work`. Contract package 44/44 pass.
- The per-site `outer.reborrow(grant, WORK)` workaround was removed from `maintenance_retirements_step_resident` and `close_owned_step_resident` (store `runtime-seed-construction-and-owned-close`). The quote == receipt law (`a_cold_maintenance_step_receipt_never_exceeds_its_store_quote`) still passes in the durable-group run; with narrowing disabled and the workaround removed it failed (receipt 4112 > quote 4096), so the root fix is what keeps it green.
- Callers audited by grep (about 60 sites: plugins, framework, tests, ticket scratch). Verified by the gates below: typed-ops, 2D, 3D, the durable group. Callers that wrap with their own `effect.reborrow(...)` (mesh owner, store cold close, 3D tests) are now idempotent. I found no caller that needed the widened extent, and none was changed. Callers in crates not built by these gates (energy bridge, draw, flow, mesh-engine, stdio, process) are not verified.

## Results
1. Frame package 7/7; contract package 44/44; `semio-framework-value` lib 3/3.
2. `semio-os-store-durable-group-tests`: 35 passed, 12 failed (baseline 32/15).
   The 14 step-14 binding refusals are gone; one cost failure (`...receipt spends more than quote`) is fixed by B. The remaining 12 fail one layer later, independent of A and B (the same 12 fail with narrowing disabled):
   - 10 with `original work requires its original caller loan` (`OriginalWork::prepare_for_action` with `recipient == None`, `work-action/⚙️operation/🦀️.rs:155`), seen in the `journal-commit-cancellation-and-stage-error-laws`, `map-host-slot-foreign-anchor-and-carrier-laws` and `map-assembly-and-decision-laws` tests;
   - `durable_binding_plans_before_consumption...`: `prepared retirement requires its borrowed producer`;
   - `durable_map_three_store_assembly_late_member_rejection...`: `assembly Store admission retains its original receiving refusal`.
   These are the next root cause (a prepare or cleanup turn run on an `OriginalWork` without its loan); not fixed here.
3. `semio-plugin-instance-typed-ops`: 11/11.
4. 2D unit lib (`editor/tests/unit`): 119/120, only `original_node_emission_publishes_and_undoes_with_exact_receipts` fails. (`semio-s-artifact-puzzle-2d --lib` 21/21.)
5. 3D `editor-gestures`: 51/51, `one_mutation_publishes_in_a_bounded_size_independent_number_of_host_turns` passes (8 turns).

## Files changed
- `🧰️framework/🔨️modules/🌱️value/🛬️decode/🏭️construction/📦️effect/🧳️frame/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/🎟️authoring/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/🎟️authoring/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close/🦀️.rs`
- this report

`admit_member_store!` untouched. Logs under `T/🗑️generated/durable3/` removed.
