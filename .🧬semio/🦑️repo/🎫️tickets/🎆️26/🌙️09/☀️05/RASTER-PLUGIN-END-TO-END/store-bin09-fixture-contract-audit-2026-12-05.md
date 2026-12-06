# Store Bin 09 Fixture Contract Audit

The `canonical-indexed-octet-test.log` build reports 124 compiler errors across four authored fixture modules: canonical reader (41), bounded-value retirement (35), borrowed canonical edit (30), and canonical edit unit tests (18). The main categories are E0308 type mismatches (30), E0061 changed call arities (30), E0609 missing result fields (26), E0599 removed methods (15), and 24 further trait/signature errors. These counts describe the first compiler pass and do not establish the number of underlying root changes.

Most diagnostics cluster around the same custody contract changes. The old factory fixtures accept an `Arc` or value and a grant and inspect a returned `.result`; the current factory traits require original `Option` source slots, a funded `RetainedAllocationEffect`, and an explicit producer reply plus recovery method. The former boxed `RetireOwned::retirement` implementation now needs its typed `RetirementCursor` and `retirement_seed`. Retirement `close_step` now receives body and effect and may return `RetainedWorkPoll::Pending`; code that unconditionally uses `.result` or `.unwrap()` must drive the actual pending lifecycle. Some reader fixtures also assume `Arc`/`AsRef` where the current root is `SharedOriginalStorage`.

A focused migration can preserve the matrix by updating the shared per-module factory drivers and borrowed owner fixtures first, using current test examples such as Store bin-02’s `ExactDemoInitialSnapshotRetirementFactory` and the canonical source’s typed `retirement_seed`; then repair each module’s pending/complete loops with genuine original effects and retain all allocation, release, cancellation and ownership assertions. This is a bounded fixture migration but not a mechanical rename or a safe blanket deletion: multiple custom factory implementations and explicit resource-accounting laws need review. No production changes or target-directory edits were made.

The newer indexed-octet test is mounted directly in the canonical crate, independent of bin-09; the owning agent reported that focused test passed. Bin-09 itself remains uncompiled and unverified.

## Migration in progress

The canonical unit fixture producers now delegate to the current owned and shared retirement factories. The borrowed-map lifetime now uses a typed field cursor and the existing Arc lease owner, preserving the map-before-lifetime release assertion. The reader producers use the same current factories and preserve the original admission counters. A bin-09-only test dependency supplies the existing finite `EffectBank`; the shared fixture helper records actual Work and physical progress, and reader root identity now uses `SharedOriginalStorage::identity`. These edits are incomplete and have not yet been compiled. Capacity status at 03:28 UTC reported negative spare memory while the active Raster and browser builds held grants; no compiler was started.

## Validation at 04:10 UTC

The isolated native bin-09 suite compiles and its latest complete run passed 34 of 35 tests. The remaining large-domain case exhausted the prior fixed 100,000-turn fixture loop while still progressing (156,305 completed bytes, phase 0, one-byte next quote); the authored case includes 65,536 bytes of text. The success driver retains its decoder continuation, and its specific loop now derives an additional finite allowance from three times the independently serialized fixture length, reflecting the native semantic, identity and hash traversals. The targeted rerun subsequently passed, followed by the full suite as recorded below. The earlier real fixed 4,096-byte success-path frontier was 4,832 bytes; success grants now use the actual quoted demand while undergrant and zero-allocation checks remain. No production source was changed in this migration.

## Final result

The full isolated `semio-os-store-tests-09 --lib` suite passed **35/35** on 2026-12-05, including the independent serde and BLAKE3 oracles, original-owner identity, zero-allocation denials, cancellation, and measured physical receipt laws. The single 65,536-byte large-domain law also passed separately. The complete run used the root workspace lock copied to ticket-generated storage, an offline single-job pinned toolchain through `repo capacity run --memory=768` and `repo tools exec cargo`, and isolated `/private/tmp/rx18/{f,g,j}` targets; it did not use main build targets.

Changed test sources:

- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️canonical-edit/📖️reader/🧪️tests/📖️reader/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️canonical-edit/🧵️borrowed/🧪️tests/🧵️borrowed/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️canonical-edit/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/♻️bounded-value-retirement/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍎️bin-09/📦️packages/🦀️rust/Cargo.toml` adds the existing EffectBank as a test-only dependency. The parent reconciled the live root lock separately.

The fixture driver carries one original producer action across pending/recovery, settles Work and pays reply and producer handoff receipts against the finite EffectBank. Snapshot roots use issued `SharedOriginalStorage`; successful turns fund actual demand while deliberate denied axes remain denied. Sealer construction now checks the true source and edit layouts and quotes copy and capacity independently. The final complete execution log is `🗑️generated/store-bin09-fixture-final.log`.
