# Emit.ephemeral_writes

## What was missing
- `Emit` (semio-plugin-decl-emission) had no `ephemeral_writes`, but dispatch (`instance/dispatch/staging/emit`) already destructured it (E0026).
- `EphemeralWrite` (`window/transient/ephemeral-write/rs`) was never mounted in `window_transient`, so it did not compile. It also needed `ErasedWindowTransientStoreOwner::write_latest`.
- `ArtifactToolPublicationLane::EphemeralWrite` did not exist, although ingress already matched on it.
- The ephemeral-write test was not mounted in any test host.
- No producer exists. Only the dispatch refusal and the test fixture reference the lane.

## Changes
- `plugin/declaration/emission/rs`: `pub ephemeral_writes: Vec<EphemeralWrite>` (docstring, `Default`, import). The crate already depends on semio-plugin-window-transient, so no Cargo or cycle change.
- `plugin/window/transient/rs`: mount and re-export `EphemeralWrite` and `EPHEMERAL_WRITE_MAXIMUM`. Add trait method `write_latest` and its impl delegating to `write_latest_typed`.
- `plugin/declaration/job/bounded-proof-and-factory-registry/rs`: add the `EphemeralWrite` lane variant.
- `plugin/retained-command/mounted/frontier/rs`: exhaustive destructure plus the drained check.
- `plugin/instance/typed-operations/.../typed-operation-unit/rs`: refuse non-empty `ephemeral_writes` when the lane is undeclared. When declared, refuse with "publication unit is not landed", so nothing is silently dropped.
- Dispatch refusal (`instance/dispatch/staging/emit/rs`) is unchanged and correct.
- Tests:
  - `plugin/mounts/wp1-foundation/test-hosts/window-transient/rs` mounts the ephemeral-write tests.
  - `window/transient/tests/ephemeral-write/rs`: `crate::` changed to `super::` for the sibling module, plus a registry close helper.
  - `plugin/tests/composition/emission/rs`: `default_emit_carries_no_ephemeral_writes`.
- No schema, JSON, WIT or TS twin for `Emit` exists.

## Cargo
- `check` of semio-plugin-decl-emission, window-transient, instance-dispatch, retained-command: OK.
- `check` of the same four plus instance-typed-ops, instance-app, decl-app: OK.
- `test -p semio-plugin-tests-19 --lib ephemeral_write`: 3 passed.
- The new `Emit::default()` test is in the semio-plugin test tree and was not compiled or run here.

## Open
- The EphemeralWrite publisher (one unit after the durable lanes, via `write_latest`) is not implemented.
- `lane-parity.test.ts` expects `TypedOperationResultLane::EphemeralWrite` mapped to "ephemeralWrite". That enum and the page fixture have no such lane, and the write is documented as having no result page. The test still fails and needs a design decision.
