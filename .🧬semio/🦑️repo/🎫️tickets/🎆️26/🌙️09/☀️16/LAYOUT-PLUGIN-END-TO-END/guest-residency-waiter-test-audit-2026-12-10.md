# Guest Residency Waiter Fixture

The natural regression home is `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧪️tests/🔬️unit/🧊️guest-residency-and-codec-laws/🦀️.rs`, included as the `unit` module in crate `semio-hub-trusted-catalog-laws` (repo project `@semio-tech/hub-trusted-catalog-laws-rs`). Existing selector: `unit::concurrent_operations_share_one_compile`.

`residency_ledger(budget)` creates a real `GuestResidencyLedgerV1<Vec<u8>>`; `TestControl::new().context()` supplies cancellation but its clock always returns zero. The concurrent test asserts shared compilation only. Off-worker cancellation tests exercise `interpret_off_worker`, not a waiter blocked on the residency slot mutex. A deterministic new test can gate the first compile with a oneshot or Notify, start another acquire with a separate control, cancel it or provide a controllable deadline clock, assert prompt refusal while the first remains gated, then release the first and confirm a single compile and normal reuse.

The live `acquire` path has a bound waiter helper as of this inspection; `remeasure` still uses an unbounded slot mutex wait and has a `context` argument. No edits or test runs were made.
