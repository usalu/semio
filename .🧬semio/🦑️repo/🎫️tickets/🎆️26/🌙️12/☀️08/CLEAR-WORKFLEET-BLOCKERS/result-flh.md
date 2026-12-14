# Result FLH (Wave 12/13 Morning): semio-os-flow-host

All paths under `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/` (`H`). Test run: 148 passed, 0 failed (was 42 passed / 105 aborted).

## Done

1. Original caller loan for history (product, no shim).
   - Cause: history dispatch built an `EntityIdentityAuthority` without a Work lender, so every recorded edit refused with `UnsupportedOwner "original work requires its original caller loan"`.
   - Model (same as `MountedIdentityWork` / `with_forwarded_identity_work` in the plugin crate): the turn owner lends the snapshot `StepContext::native_encoder_work()`; the host dispatches every history row, undo and redo under it.
   - `FlowHost::lend_history_work(NativeEncoderWork)` / `take_history_work()` (new field `history_work`); `FlowHost::dispatch_history(store, work, command)` is the single dispatch path (replaces the three `history_identity!` uses in product). Without a lent loan the store refuses honestly (kept as `HistoryRefused`). The turn owner charges `take_history_work().performed()` back with `cx.consume_fuel`.
   - Files: `H/🌳️host-evaluation-history/⏪️undo-redo-history/🦀️.rs`, `H/🏠️flow-host/🦀️.rs`, `H/✏️host-authoring/🏗️construction-and-registry/🦀️.rs`, `H/🧹️retirement/🦀️.rs`, `H/🧱️flow-host-model/🦀️.rs` (unused import), `H/🦀️.rs` (unused test import).
   - Production wiring: `flow_host_with_session(snapshot, session, grant, cx)` now takes the turn `StepContext` and lends its Work (`FlowHost::lend_history_work_of_turn(cx)`); the turn owner ends it with `FlowHost::settle_history_work(cx)` (charges `performed()` via `cx.consume_fuel`). Caller `H/📥️evaluation/🧪️tests/🔁️math-resume.rs` goes through `caller.turn`. New test `flow_host_with_session_records_history_under_the_turn_loan` runs this production path (add_widget, no history fault, undo, loan still lent until settled).
2. Fixture Drop: `FixtureRegistryHost::drop` no longer panics while unwinding (`std::thread::panicking()` forgets the host instead of closing). File: `H/🧪️tests/🔬️unit/🧰️fixture-session-operators-and-registry-host/🦀️.rs` (also `original_history_work()` / `with_history_work()` fixture helpers; the lent snapshot aliases its caller's cancellation, so the fixture caller is intentionally leaked per test process). Dev-dependency `semio-framework-job` with `testkit` added to `H/📦️packages/🦀️rust/Cargo.toml`.
3. Coalesced-tick parking: `evaluate_cold_step_with_seeds` now moves the parked wave (and the remaining rows) into the pending publication when it begins it, so the final publication step restores it instead of retiring it; `prepare_preview_evaluation` simplified accordingly. File: `H/🌳️host-evaluation-history/🧮️evaluation-steps-and-tree-building/🦀️.rs`. The law test additionally used a wall-clock budget (`flow_eval_tick_budget(None)`), which flaked under load; it now uses `EvalStepBudget::dispatches(FLOW_EVAL_TICK_STEP_BUDGET)` (`H/🧪️tests/🔬️unit/🔁️extension-bridge-and-chain-census-laws/🦀️.rs`).
4. Other product bugs found and fixed on the way (all were red):
   - Cycle drop dropped every edge of a cycle instead of only the closing one: `raw_dag_snapshot` now checks against kept edges (`H/🌳️host-evaluation-history/📝️dag-sync-widget-properties-and-canvas-settings/🦀️.rs`).
   - `collapse_selection` leaked two counted shared aliases (`kind_infos`, `channels`) -> now retired (`H/🌳️host-evaluation-history/🗜️clusters/🦀️.rs`).
   - Cold facade `tick_cold` captured the baseline twice without finishing the geometry membership; it now finishes it like the fixture helper (`H/⏱️eval-session/🌡️baseline-tick-sync-and-eval-json/🦀️.rs`).
   - Prepared window latch could not be told from a ticked one, so a never-ticked window never owed its first hop: new latch field `fresh` (set on prepare, cleared on arm/outcome/abandon/publish; `window_tick_owed` honours it, `working` does not) (`H/📥️evaluation-source/🔒️window-latch/🦀️.rs`, `H/⏱️eval-session/🔒️window-tick-latch/🦀️.rs`).
   - Stale tests fixed: neural-cache temp alias, session close loops (`retire_cold`), brep engine edge ids, refused-gesture journal expectation.

## Registry generation (3 former reds, now green)

- Decision: an injected registry carries its generation explicitly as part of its value: `FlowHost::with_operator_registry(registry, generation)`; `operator_registry_generation()` returns it (new field `injected_registry_generation`; `H/✏️host-authoring/🏗️construction-and-registry/🦀️.rs`, `H/🏠️flow-host/🦀️.rs`, `H/🧹️retirement/🦀️.rs`). Fixtures stamp the global generation at construction (`FixtureRegistryHost::new`) or an explicit one (`new_at`).
- Eviction: `invalidate_for_flow_extension_registry` now evicts the retained neural cache (`begin_epoch` + `sweep`, `H/⏱️eval-session/🧩️extension-generation-and-preview-retention/🦀️.rs`). Caveat: this sweep moves entries into the cache's `displaced` set (freed at cache close); it is NOT charged to the turn loan, because the cache API has no fuel-funded eviction path. Charging it to the loan would need a new `NeuralCache` step API.
- Test fix: `a_superseded_registry_generation_...` settles the replay hosts' baseline publication before install (as the sibling law does).

## Verified by

- `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-os-flow-host`: 148 passed, 0 failed.
- `check -p semio-os-flow-wasm -p semio-os-flow -p semio-os-flow-host-core -p semio-os-flow-host-session --tests`: rc 0 (flow-wasm and flow are the only direct dependents).

## Not done

- Eviction not funded by the turn loan (see caveat).
- `semio-os-flow-host-laws` (owns `recorded-math-resume`, edited for the new `flow_host_with_session` signature) was not compiled or run by me.
- `settle_history_work` has no production caller beyond the host builder's turn owner contract; no end-to-end app run.
