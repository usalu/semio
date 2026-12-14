# Lane NO: native-owned test-target migration

## Finding

Most of the "about 20 failing test targets" were not stale. `cargo check -p <crate> --tests` from the root ignores dev-dependencies of these crates, because they are path dependencies and not workspace members. That produced the bogus `serde_json`, `testing_admission` and `from_owner` errors (lane SD's tip). Checked with `--manifest-path <crate>/Cargo.toml`, the main crate `semio-framework-value-native-owned` compiles and passes all 19 test targets unchanged (lib 5, native-map-public 3, original-projection 1, persistent-list 3, record-ordinal-leaf 3, recursive-receiver 1, sequence-storage 2, source-accessors 1, native_fields 11, native_mapping 3, native_result 1, native_sequence 4, native_shared 6, native_slot_custody 2, native_work 16, record_matcher_driver 2, record_source 2, refusal 4, set_receiving 1). Real drift sat in 6 sibling crates under `🛬️decode/🧳️owned/`.

Verification: system-cargo fallback (`--config build.rustc="rustc" --config build.rustc-wrapper=""`, private target dir under `🗑️generated/no`) with `--manifest-path`. `repo cargo` still refuses with `stale-binary-contract` (reinstall running); re-run `repo cargo --store=shared --configuration=prototype -- test -p <crate>` once it finishes.

## Per crate

| Crate (`🛬️decode/🧳️owned/...`) | Before | After |
| --- | --- | --- |
| `semio-framework-value-native-owned` (`📦️packages`) | 0 errors with `--manifest-path` (bogus 500+ from the root) | 19 targets green |
| native-reservation (`🌳️value/🎟️reservation`) | 1 test failing | 2 passed |
| native-record (`🧩️record`) | 1 test failing (`seedParts` 74 vs 90) | 4 passed |
| native-schema (`🧩️record/🔎️schema`) | 1 test failing (seed cancel cuts) | 4 passed |
| native-tree-engine (`🌳️value/🧱️bulk`) | test target: 21 compile errors | 1 passed |
| native-default (`📥️default`) | lib test 34 + placement 3 compile errors, pending-leaf failing | 9 + 2 + 1 passed (+1 doctest) |
| native-shared-engine (`🔐️shared-slots`) | lib test 60 compile errors | 3 passed |
| the other 8 crates (source, record-machine, list, storage, try-map, contract, protocol, original) | already green | green |

## Semantic notes

- **reservation**: `receive_retirement`'s closure cannot record work through the effect, and the frame now rejects a child `work` that differs from the work recorded in the original performed receipt (`receiving work report differs from its original performed receipt`). The close helper now drives `receive_allocation_effect` and records `effect.performed(work)`. Same laws are asserted (work 5, born/released, bank accounting). Possible library gap: `receive_retirement` has no way to record non-zero child work.
- **record / schema**: `seedParts` is now 74 (was 90) and `seedCancelCuts` is `0..=76`. Updated in `🌳️source/🔣️key-query.json` and its schema twin `🧬️key-query.json`. The count reflects the current `NativeSchemaKeyFrame` seed layout (a peer edited `🗝️key-frame.rs` today).
- **tree-engine**: the hand-rolled advance/take/close loop is replaced by the shared `receiver-driver.rs` (`admit`, `receive_cut`, `retire`, `close`, `close_source`), which already asserts per-axis denial, zero work and heap on denied turns, funded work, cut prefixes and funded close. The `limits` quote check is dropped, because `advance_work_demand` no longer exists. Added dev-dependencies (native-owned with `testkit`, testing-admission, testing-allocator, serde_json).
- **default**:
  - The lib-internal tests are now the integration target `default_work` (registered in `Cargo.toml`, `#[cfg(test)]` hook removed from the lib), because the shared driver needs native-owned, which depends on this crate.
  - Same laws via `DefaultReceiver` and the shared driver: arrays/tuples against serde, cancel cuts, large ZST array work lower bound, empty array, leaf payload shape (copy bytes equal `size_of::<Option<T>>`, one work unit), zero-work does not start the effect, grants.
  - Changed: "refused allocation leaves the default failed until paid close" becomes the driver's law (one refused allocation, work and heap exact, the receive then completes).
  - Changed: "missing recipient leaves default retryable" becomes "a nested (control) advance is refused before any effect and the default stays retryable", since defaults are local-only now.
  - Changed: Overrun now fails its turn without placing output, because `NativeDefaultValueCursor::output_ready` is true whenever output is present.
  - `pending-leaf.rs`: the leaf cursor no longer holds the pending state (`advance_pending()` is always false, terminal-empty), so the pending law is observed on the `OriginalEffectAuthority` (`has_pending_action`, `finish` refused). A recorded zero-work, zero-progress reply now transfers free (work 0, no admission); the test asserts that.
  - `original-default-placement.rs`: imports only.
- **shared-engine**: three lib tests in `🔗️sealed-shared-receiver/🧪️tests/🦀️.rs` rewritten on `receiver-driver.rs` (cfg(test) re-exports `owned` and `driver` added to the shared-engine lib root; the shared `📥️driver` helper now uses absolute `semio_framework_value_native_owned::` paths and `include_str!`, so it is valid in both hosts). Prefix-cancellation and transfer: same laws (foreign Source refused once bound, no reserved child, pointer-stable take, value). Callback refusal: asserts the refused turn leaves the child address unchanged and no output (refusals only occur at nested turns now). `original_effect_recovery_gates_native_receiver_close` is replaced by `pending_original_effect_gates_native_receiver_close`: the removed control recovery frame API (`pending_recovery`, `resolve_allocation_callback`, `NativeDecode*Issuer`, `has_pending_recovery`) is gone, and pending actions are no longer observable between driver turns, so the test is weaker. It asserts the fixture's `closeAllowed=false`, that close demand is refused while `advance_pending`, and that a funded close completes.

## Files

reservation `🧪️tests/🦀️.rs`; record `🌳️source/🔣️key-query.json`, `🌳️source/🧬️key-query.json`; tree-engine `Cargo.toml`, `tests/original-tree-work.rs`; default `🦀️.rs`, `Cargo.toml`, `🎟️work/🧪️tests/🦀️.rs`, `tests/pending-leaf.rs`, `tests/original-default-placement.rs`; shared-engine `🦀️.rs`, `🔗️sealed-shared-receiver/🧪️tests/🦀️.rs`, `🔗️sealed-shared-receiver/🧪️tests/📥️driver/🦀️.rs`.

## Follow-up (2026-12-09)

- Accounting hole confirmed and fixed: `receive_retirement` passed the closure only `(grant, effect.actual())`, so non-zero retirement child work could not reach the effect receipt and `run_producer` rejected it ("receiving work report differs from its original performed receipt"). The library (`🛬️decode/🏭️construction/🦀️.rs`) now records unrecorded child work on the effect after the closure, as `receive_allocation` does, and refuses with a work-limit failure when the authority is exceeded.
- Law test: the reservation `Turn::close` helper is back on `receive_retirement` with a work-reporting `close_step`; it fails without the fix and passes with it (reservation 2 passed).
- Re-run with the fallback cargo after the change: main crate, default, record-schema, shared-engine (3) green.
- shared-engine recovery law: the interruption/recovery frame law is covered end to end by `nested_shared_receiver_cancels_partial_seed_after_recorded_post_unwind` (unwind inside the original effect, resume via the same authority, asserting call and recover counts); `pending_original_effect_gates_native_receiver_close` stays as the close-gate law. The removed pending-recovery API has no new equivalent.
- `repo cargo` re-run: still pending the reinstall (stale-binary-contract); not re-verified through it.

## repo cargo re-run (2026-12-09 evening)

| Crate | Result |
|---|---|
| reservation | `repo cargo` pass (2 tests) with the `receive_retirement` accounting fix |
| tree-engine (bulk) | `repo cargo` exit 0 (exit code only) |
| default | `repo cargo` exit 0 (exit code only) |
| shared-slots (shared-engine) | `repo cargo` exit 0 (exit code only) |
| construction (decode lib) | `repo cargo`: 1 failure, `original_decode_envelope_keeps_result_and_context_refusal`; not caused by the retirement fix (test does not call `receive_retirement`, library last edited 12-06). Fixture context in `🫴️recipient/🔁️continuation/🧪️tests/🧫️fixtures/🔣️.json` updated to the library's current refusal text ("unresolved Work outside its resident receiving frame and Source"). NOT yet re-verified. |
| record, record/schema | earlier `repo cargo` exit 2 without output, cause unknown; NOT yet verified |

Verification blockers: `repo cargo` refused (disk gate, then untrusted tool registry until the next install); plain system cargo is killed (exit 143) by the memory warden. A `repo capacity run --memory=3072 -- cargo test` run of decode, record, record/schema (script and logs in `🗑️generated/no/`) was queued at 21:45; after 30 min its executor (pid 7462) had no child process and the log was unchanged. Still to do: confirm these three and the fixture fix, then confirm everything with `repo cargo` after the install.

## Final (2026-12-09, install fc577cbda8c4)

All through `repo cargo --store=shared --configuration=prototype -- test --manifest-path <crate>`, one at a time, exit 0 each:

| Crate | Result |
|---|---|
| reservation | pass (2 tests), includes the `receive_retirement` accounting-fix law |
| tree-engine (bulk) | pass |
| default | pass |
| shared-slots (shared-engine) | pass |
| construction (decode lib) | pass; the stale continuation fixture context was updated to the library's current refusal text |
| record | pass |
| record/schema | pass |

The earlier exit 2 runs of record and record/schema were the repo tool and capacity scheduler stalling, not test failures. Superseded earlier notes about pending re-verification no longer apply.
