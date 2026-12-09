# Window Native Suite 2026-12-05

Package: `semio-plugin-window-config-original --lib` (16 tests). Run: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-plugin-window-config-original --lib`.

## Failure list before (fresh baseline, 6 passed, 10 failed)

1. `preview_epoch::original_epoch_selected_child_birth_keeps_exact_receipt`: unwrap of "original Job retirement requires its existing decoder receipt".
2. `preview_epoch::original_epoch_defers_semantic_birth_until_displaced_custody_clears`: "epoch order owner closure stalled".
3. `preview_epoch::original_window_epoch_publishes_complete_pair_and_cancels_private_pair`: preview quote 27,552 B copy / 27,248 B capacity above the 4,096-B declared body.
4. `retained::command::original_mounted_window_command_admits_exact_framed_source_and_native_state`: unreceipted 23,072-byte allocation.
5. `retained::command::original_mounted_window_command_cancellation_retires_partial_native_sources`: same.
6. `retained::command::original_mounted_window_command_release_denial_preserves_original_closure`: same.
7. `retained::typed_pack_load::native::original_saved_window_native_pair_and_framed_sources_replay_exact_operations`: same.
8. `retained::typed_pack_load::native::original_saved_window_cancellation_retains_both_original_input_shapes`: same.
9. `semantic_preview::native_semantic_producer_layout_fits_original_grant`: producer 27,248 B against the 4,096-B body.
10. `semantic_preview::original_window_semantic_preview_matches_portable_outputs_and_retains_boxed_press_sources`: "original slot read changed its actual Source or Work".

Already green in the baseline: `pair_header_fits_mounted_copy_policy` (the 48,912-B header is gone, the staged `WindowPairAdmission` fits), `empty_fields_fit_mounted_copy_policy`, `native_preview_birth_layout_fits_original_grant`, both capture tests, the command denied-axes test.

## After the first repair round (9 passed, 7 failed)

Fixed: 1, 5, 8 (and the five 23,072-byte receipt failures reduced to 4, 6 and 7 with different, later causes).
Remaining: 2, 3, 4, 6, 7, 9, 10. See below.

## Root causes and repairs

### Unreceipted 23,072-byte allocation (items 4 to 8)

`size_of::<OriginalArtifactPairReceiving<State>>()` is 23,072 bytes. Stage 1 of `TypedWindowConfigPackLoad::advance_native` stepped the staged pair through `effected(...)`, which opens a decoder allocation effect (`with_allocated_effect`) and then discarded the `RetainedCloneProgress` returned by `pair.step` (`.result.map(|_|())`). The decoder settled the physical marker with its ledger, but only construction steps (`receive_construction_step_typed`) post a construction receipt, so the fixture saw 23,072 requested bytes against a zero receipt on both the business and the construction receipt.

Repair (`📥️retained/📦️typed-pack-load/🛬️native/🦀️.rs`): new `effected_posted` runs the same allocation effect inside `native_step` / `receive_construction_step_typed`, so the progress the pair step returns (storage capacity, copied bytes) is posted as the construction receipt and settled against the turn grant. Work is charged as one construction unit plus the inner effect work. Only the pair stage uses it. The other `effected` call sites (wire operation and projection stages) were left alone until a run shows the same hole there; the later 48-byte failure in the command success test (turn 3933) is probably one of them.

### Epoch test without decoder receipt (item 1)

`close_selected_birth` retires through the decoder, which requires an existing decoder receipt (`retire_with` refuses `self.receipt == None`). The test closed on a fresh decoder. Repair: the test now opens a receiving scope first (`receive_nothing`).

### Command release-denial fixture (item 6)

The fixture waited for `command.pack.is_some() && command.construction.terminal_is_empty()`. `Construction` keeps its live admission until `close`, so it is never terminal while the command is open and the loop ran out of turns (`expect("original framed source must reach command custody")`). The fixture now waits for `!command.construction.resume()`.

### Slot read bound to Source (item 10)

`RetainedOriginalRead::authenticate` admits a retiring effect only if it matches the read's Work binding or carries a Source (`admits_between_actions`). The fixture's `typed_close` retired a `RetainedOriginalSlot` through `close_original_effect_step`, which carries no Source. The framework provides `close_original_source_effect_step` for exactly this ("a resident read born under an earlier Source dispatch returns under the live one"); `typed_close` now uses it.

### Structural size failures (items 3 and 9): not resolved

The producer birth quote cannot be fixed by one more split. Measured sizes (bytes): `NativeSemanticPreparation` 27,248; `PostCustody` 13,648; `NativeReceivingEffect<ValueError>` 5,584; `NativeReceivingEffect<OriginalRetirementFailure>` 5,904; `FactoryAuthority` 1,552 (two held, 3,104); `SemanticEdit` 1,584; `RetainedCloneClose` 624; `Projection` 440; `ArtifactReplayPreparationRequest` 296. The fixture grant allows 4,096 B of capacity per quote. A single `NativeReceivingEffect` frame is already larger than that, and the producer holds one inside `PostCustody` plus its own frames. So boxing `custody` (13.6 KB) only moves the oversized capacity to the box birth. The producer can meet the 4,096-B body only after `NativeReceivingEffect` itself becomes a staged owner (frame fields born separately, each below the body), after which `PostCustody`, the producer and `FactoryAuthority` pairs follow with the same staged-placement pattern already used for `OriginalArtifactPairBirth`. That is a framework change across `semio-framework-value-native-owned`, `os-store-replay-operation-native` and its post module; it was not attempted here because every native verification cycle costs 2 to 4 hours on the saturated host.

## Diagnostics added for the next cycle (tests only, plus one production accessor)

- `TypedWindowConfigPackLoad::diagnostic_stage()` (read-only accessor) so pack-load and command fixtures print the stage on a stall or receipt mismatch.
- Command fixture prints heap, load phase and stage on a receipt mismatch.
- Epoch fixture prints per-partition terminal flags on a closure stall.

## Files changed

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/📥️retained/📦️typed-pack-load/🛬️native/🦀️.rs` (`effected_posted`, `diagnostic_stage`)
- `.../🛬️native/🧪️tests/🦀️.rs` (stage and construction receipt diagnostics, stall message)
- `.../📥️retained/🎞️command/🧪️tests/🦀️.rs` (release-denial wait condition, diagnostics)
- `.../🔒️epoch/🧪️tests/🦀️.rs` (`receive_nothing`, stall diagnostics)
- `.../🧬️preview/🧪️tests/🦀️.rs` (`typed_close` through the Source effect, extra layout sizes in the producer assertion)

## Status

The second repair round (receipt posting verified green in round one; epoch receipt, release-denial wait, Source close and diagnostics unverified) is queued as one native run, relaunched by `/private/tmp/claude-501/-Users-ueli-Documents-semio/3f533096-66fa-406b-bfca-6f35e6c7e9a3/scratchpad/window/run.sh` with its log in the same folder. It stalled on the host disk watermark (below 17.5 GiB free). The suite does not pass: items 3 and 9 need the `NativeReceivingEffect` staging described above, and items 2, 4 and 7 await the diagnostics of that run.

## Round 3 (agent hand-over notes, 2026-12-05 evening)

State: the round-2 native run (`scratchpad/window/run.log`) was still in source admission and disk-watermark waits (13 GiB free, 17.5 GiB hard watermark; two 30-minute waits so far) with no per-test result yet. No second job was started.

### Structural analysis (no code changed for it yet)

Every quote in the preview fixtures is capped at 4,096 B of copy and capacity, so every heap box in the producer chain must be at most 4,096 B, not only the producer. Estimated composition (from field types; the audit test below prints the exact numbers):

- `OriginalReceivingPrimary` is about 3.2 KB: seven inline `Option<ValueError>` (80 B each), `OriginalRetirementFailure` (~420 B), `NativeAllocationFailure` (eight `NativeAllocationRefusal` plus four `ValueError`, ~1.1 KB), `NativeDecodeAllocationOutcome` (~400 B), the live `OriginalConstructionCompletion` (~500 B). It is inline on purpose (no allocation after a refusal).
- It occurs twice per `PostCustody`: in `frame: NativeReceivingEffect<Failure>` (5,904 B) and in `outcome: NativeReceivingEffectOutcome<Failure>` (`NativeReceivingEffectFailure.receiving`, ~3.8 KB). That is 9.7 of the 13,648 B.
- Removing both primaries still leaves `PostCustody` near 7.2 KB, so `OriginalPostRead`, `PostDrive`, `RetainedCloneClose` (624 B) and the authority must be measured and split as well; the producer additionally holds `HoldCustody`/`SourceHold`, two `FactoryAuthority` (3,104 B), `SemanticEdit` (1,584 B).
- A frame-local fix is not enough: `NativeReceivingEffect::empty()` is `const`, `Default` and vacant-field placement allocate nothing, and `OriginalReceivingPrimary` is a public type used in about 300 files (33 files use `NativeReceivingEffectFailure`, 247 `.receiving` accesses). Boxing the primary needs a paid birth of the box before the frame leaves `Phase::Empty`, a paid re-birth after `take_assembled` moves the box into a failure, and exact heap-equals-receipt accounting in every frame user. That is a framework-wide change, not a producer change.

### Added (measurement only)

`post/🦀️.rs` test `layout_audit::post_custody_layout_sizes` prints the exact sizes (`-- --nocapture`, package `semio-os-store-replay-post`): PostCustody, OriginalPostRead, authority, both frames, outcome, RetainedCloneClose, PostDrive, Primary, ValueError, OriginalRetirementFailure, NativeDecodeAllocationOutcome/Progress, OriginalEffectAction. Run it as the next job after the pending run; it decides where the 4,096-B cuts fall.

### Non-structural items still waiting on the run

- 48 B unreceipted allocation: `effected` call sites in `typed-pack-load/native` (lines 381, 432, 443, 444) all discard the `RetainedCloneProgress` they produce; the same `effected_posted` treatment applies once the diagnostic stage shows which one.
- Pack-load replay stall and epoch closure stall: read the `diagnostic_stage` / per-partition prints in the run log.

### Measured sizes (layout audit, `semio-os-store-replay-post`, 2026-12-06)

PostCustody 13,648 = OriginalPostRead 2,928 + authority 96 + frame 5,904 + outcome 3,584 + RetainedCloneClose 624 + PostDrive 432 + pending/flags. OriginalReceivingPrimary 3,008; frame without primary 2,896; outcome without primary 576; ValueError 80; OriginalRetirementFailure 400; NativeDecodeAllocationOutcome 384; NativeDecodeAllocationProgress 648; OriginalEffectAction 592.

Consequences: pre-born boxed primary (3,008 B, one quote) brings the frame to 2,904 and the outcome to 584 inline. PostCustody then needs `read` (2,928), `frame` (2,904) and `outcome` (584) as separately born boxes, leaving about 1.3 KB inline. The producer (27,248) minus custody (13,648) is still 13,600: factory pair 3,104, edit 1,584, RetainedCloneClose 624, projection 440 plus HoldCustody/SourceHold (not measured, pub(crate)) and the remaining small owners; each of the large ones needs its own box, all born by paid staged steps.

### Round 3 results (window2 suite, 11/16)

Command admit test now passes (effected_posted conversions confirmed). Remaining: producer layout and epoch pair (structural), semantic preview (typed_close quote copy 5,016 / capacity 3,776 / depth 5, owner unidentified), pack-load replay (stalls at the pair demand gate), epoch defer (zero demand on the partition address). Diagnostics for the last three are in the next suite run.

### Round 3b (2026-12-06): state at hand-over

Native suite: 11 of 16 pass (command admit passes since the four discarded-progress `effected` calls became `effected_posted`). Failing: `native_semantic_producer_layout_fits_original_grant`, `original_window_epoch_publishes_complete_pair_and_cancels_private_pair` (both the 27 KB producer quote), `original_window_semantic_preview_matches_portable_outputs_and_retains_boxed_press_sources` (typed close of `RetainedOriginalSlot<WindowConfigMutation>` quotes copy 5,016 / capacity 3,776 / depth 5; the derived `RetireOwned` cursor of `WindowConfigMutation` is about 3.7 KB, a third oversized owner besides primary and producer), `original_epoch_defers_semantic_birth_until_displaced_custody_clears` (closure stalls with an all-zero demand on the partition address, which is the untouched shared-UTF-8 cold-release path; cause not yet identified), `original_saved_window_native_pair_and_framed_sources_replay_exact_operations` (stalls at the pair demand gate `pair_demand` returning `None`, stage 1; hypothesis: `pair_failure_demand` copy of the inline `(OriginalArtifactPairFailure, Option<..>)` leaves too little of the 32 KB copy policy for the largest vacant field, which boxed failures would fix).

Test hazard: a quote assertion that panics while owners are live aborts the whole test process ("panic in a destructor during cleanup"), hiding every later test. Run the structural tests apart: `-- --skip original_window_semantic_preview_matches --skip original_window_epoch_publishes`.

Diagnostics already in the tree for the next completed run: `TypedWindowConfigPackLoad::diagnostic_stall` (gate, copy, capacity, yield and fault flags), epoch stall tuple with the address terminal flag and next demand/work at body 0, typed-close assertion with type name and item size, leaf quote assertion with producer state.

Pool design: `receiving-primary-pool-design-2026-12-06.md`. Finding while preparing it: `NativeDecodeControl` is rebuilt every turn; the only resident decoder state is `NativeDecodeContinuation`, so the pool must be born with the continuation under a paid admission quote, and every `NativeDecodeControl::new`/`resume` caller (dozens of plugin and test files) needs either a budget or an explicit zero-slot pool. Not implemented: no frame, control or failure type was edited, because no native cycle completed after the layout audit (host warden kills with swap-ceiling cancelled every managed run since 17:30; `filt3.sh` retries in the scratchpad). Sizes: see "Measured sizes" above.

### Round 3c (2026-12-06, evening): diagnostics of the first completed filtered run

Suite (structural tests skipped): 11 passed, 3 failed.

- Pack-load replay: stage 1 stalls because the gate `pair_demand` judges `last pair quote (copy 34,800, capacity 11,136, release 0, depth 2)` against the 32,768-B copy grant: the pair's next step (an 11 KB child allocation, copy twice its size, 22,288) plus `pair_failure_demand` (12,512, the inline `(OriginalArtifactPairFailure, Option<..>)` capture slots) exceeds the policy by 2,032 B. It is the same root as the preview quotes: the inline `OriginalReceivingPrimary` inside the failure types. Shrinking the failure types (boxed primary) takes the failure capture quote below 8 KB and unblocks this test; staging the 11 KB child would be the independent alternative.
- Epoch defer: the partition address is the untouched shared-UTF-8 cold-release cursor (demand zero, depth 1, work quote 1, `terminal_is_empty` false); a wide-grant probe turn at the stall changed nothing, so the step makes no progress even with a generous grant. Cause still unknown; next probe: call `address.step` directly in the test with a fresh effect and print the `OriginalRetirementPoll`.
- Producer layout: unchanged (27,552 copy / 27,248 capacity).
