# Result DG2: controlled_diagnostic_all_owner_corpus_and_exact_admission hang (2026-12-11)

## Done
- Test lives in `semio-framework-diagnostic` lib: `🧰️framework/🔨️modules/⚠️diagnostic/🎛️controlled/🦀️.rs` (module `component::controlled_tests`, law fixture `🧪️tests/🎛️controlled`).
- Reproduced alone (perl alarm): never finished. `sample` showed the main test thread spinning in `controlled::retire::<ExpectedSet>` (drop of a half-decoded `DecodedValue<Option<ExpectedSet>>` in `decode_diagnostic`, line 201). Instrumented loop: `while !cursor.terminal_is_empty()` ran >1M iterations with an unchanging cursor.
- Root cause: `retire` built the `RetainedCloneGrant` from `next_capacity_byte_demand(65536)`, `next_release_byte_demand()` and `next_depth_demand()`. `next_release_byte_demand()` quotes with body 0 (release 3 for the 3-byte string "雪"), while the step is run with body 65536 and needs release 4. The grant was 1 byte short, the cursor returned an empty `Progress` (`bytes > grant.maximum_release_bytes`) and the loop never advanced: a livelock, not slowness, only hit when the narrow-admission case failed mid-decode of a multi-byte string.
- Fix: grant now derives from one consistent quote `cursor.next_demand(65536)` (capacity, release, depth). Coverage unchanged. Test-only file; no runtime code touched, no INSTALL REQUEST.

## Verified-by
Rebuilt via `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-diagnostic --lib --no-run`; whole lib binary under `perl alarm 300`: 25 passed in 0.67 s (the target test included, previously infinite). Debug instrumentation removed (file restored from backup, then only the grant edit applied).

## Not done / notes
- The earlier 2 h lib hang (DGH) and VTC's 20 min stall are explained by this livelock (the oracle-wait hardening of DGH was still sound).
- Underlying contract smell (not changed): `next_release_byte_demand()`/`next_capacity_byte_demand()` quote with `close_body.unwrap_or(0)` and disagree with `next_demand(body)`; other callers that mix them could livelock the same way. The same grant line exists in three other test files (not touched, not run; same latent livelock for multi-byte release): os `flow/.../vcs/🧪️tests/🌿️vcs/🦀️.rs`, `store/🧪️tests/♻️bounded-value-retirement/🦀️.rs`, `store/📨️messages/✂️clamp/🧪️tests/🦀️.rs`.
