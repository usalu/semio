# FWI result (12/11 Midday): identity-work lending + view-cache test

## Done
- Re-grep: no peer had landed `with_forwarded_identity_work`. Implemented it in `retained-command/🔄️full-operation/🦀️.rs` (crate `semio-plugin-retained-command-operation`, module `typed_operation`), next to `MountedIdentityWork`:
  - `pub async fn with_forwarded_identity_work(identity, cx, operation) -> Result<R, ValueError>`: snapshots `cx.native_encoder_work()`, lends it via `EntityIdentityAuthority::with_forwarded_work_lender(Box::new(MountedIdentityWork(..)))` and charges the performed Work back with `cx.consume_fuel` in a private `Drop` settlement guard (same pattern as the time-travel `ReprojectionWorkSettlement`), so cancellation or drop of the scope still settles.
  - Intent reconstructed from the call site (mounted-run-and-pump:203, error mapped with `ValueError::into_fault`) and the existing time-travel twin.
- Two unit tests (`publication_failure_tests`): a native receipt is refused (UnsupportedOwner) and a second lender is refused (InvariantViolated), both spending no fuel.
- `SurfaceContexts` view cache test `view_cache_hands_back_only_the_accepted_entry_under_its_digest_and_displaces_the_rest` (in `⚛️reactor/🪟️surfaces/🧪️tests/🪟️surface-context-lifecycle/🦀️.rs`): take removes, digest mismatch or refusal displaces an unshared entry (shared Arc never dropped live), put replaces and displaces; retired via `drain`.

## Verified by
- `repo cargo ... test -p semio-plugin-retained-command-operation --lib forwarded_identity`: 2 passed.
- `check --tests -p semio-plugin-instance-typed-ops`: exit 0.
- `check --tests -p semio-os-mcp`: exit 0 (no further blockers).
- `test -p semio-plugin-plugin-program --lib view_cache`: 1 passed. The surfaces source is compiled into `semio-plugin-plugin-program` (builder/program), not into runtime-ops or reactor-surfaces (those match 0 tests).

## Not done
- The fuel-charge-back path of the happy case (forwarded receipt with real Work) has no unit test: it needs the heavy forwarded allocation fixture; the equivalent law for the lender itself lives in entity-identity control tests.
