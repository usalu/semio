# Lane R2d result: semio-plugin-tests-19

Status: IN PROGRESS. Edits made from R2c's t17 log (6 passed / 19 failed); the verification run (scratch `🗑️generated/r2d/t1.txt`) was still queued/compiling when this was written. Counts below are updated per iteration.

| iteration | passed | failed | note |
| --- | --- | --- | --- |
| t17 (R2c, baseline) | 6 | 19 | causes below |
| r2d t1 | pending | pending | run after the edits below |

## Failure causes (t17) and fixes
1. window-mutation `(680,680)` vs `(0,0)` (2 tests): the helper built `EffectBank::new(Wallet::from_profile(&serde_json::json!(..)))` inside the observed window. That bank/json build is test scaffolding. Fixed by `original_step_turn_observed` (`📬️mutation/🧪️tests/🦀️.rs`).
2. "requires its original producer invocation" (preparation, window-input x4, `close_with`): owner closes ran under bank effects. Now run in a fresh original caller turn (`original_step_turn`, `funded_original`/`polled_original`, `polled_observed` in preparation tests).
3. "window partition requires its original mounted initialization" (retained-window-config, opened-actor pack-load): `capture` no longer materializes partitions. `FixtureLifetime` (config crate, `🧸️fixture`) is now public with `open_partition`/`close`; registry fixture delegates to it.
4. "Window owner must declare its original disposer birth" (pack-identity, 4 pack-load tests): test owners lacked `store_disposer_birth`; added to the macro owner and `IdentityWindowOwner` (`📷️camera-owner`).
5. transient-root registry dropped unclosed (`WindowRegistry` Drop assertion): the test now closes the registry in original turns.

## Heap window (coordinator rule)
The heap window covers the whole turn: loan, effect machinery and owner step. Only test scaffolding is outside it. Evidence in `🪟️window/📬️mutation/🧪️tests/🦀️.rs`:
- line 12: `OriginalJobFixtureCaller::admit(...)`, the fixture caller/decoder (`OriginalJobFixtureCaller` is the test fixture type from the job testkit), built before the window;
- line 16: `observe_heap_allocations_on_this_thread(|| caller.turn_with_decoder(..close_original_effect_step..))`, the window, containing the product loan and effect path;
- line 18: `caller.retire(stock)` after the window.
The earlier bank scaffolding (`EffectBank::new(Wallet::from_profile(&serde_json::json!({...})))` in the old `step_funded`/`refresh_funded`) is removed; it is the allocation that produced the 680 B and is test-only (serde_json value + wallet). My intermediate narrowing to the owner call only was reverted in favour of the whole-turn window. If the whole-turn heap disagrees with the step receipt, that is a product finding to be recorded here.

## Open (unverified)
- registration tests (`source.is_some()` after admit loop), `replace_edit` law ("law preparation did not close under its quoted grants", shared law in `🏪️store/🧬️snapshot-clone/⚖️law`), publication `terminal_is_empty` in retained-window-input, `items:0` registry sites still on the bank helper.
