# Snapshot Edit Health Export Audit

`repo tools list` fails immediately under Bun 1.4.2 with `Export named 'snapshotEditHealthScopeV1' not found` in snapshot `frozen/used`. Both snapshot `door` (static import) and build command `invocation` (dynamic import) request that name. The owner module currently exports `snapshotScopeOfOperationV1` and `snapshotUsedOfOperationV1`, but no edit-health scope proof.

The cross-module refactor is incomplete: edit-health declares `EditHealthScopeV1` with `named-tests` and `cargo-packages` proof variants, and its schema declares those variants and a relevance contract; however `waitForHealthyTreeV1` has no scope field and does not invoke or filter by the callbacks both callers already pass. Existing test-file snapshot scope computes a literal import closure and member tree, but does not by itself establish the full runtime read reach needed to filter broken lanes; Cargo package reach also needs an authoritative dependency proof. Replacing the missing function with a stub or silently removing the callbacks would leave the intended scope unimplemented, so this audit makes no source changes.

Repeated `repo tools list` reproduced the same error. A safe repair needs a complete conservative proof producer, relevance filtering in the wait, and tests for unproven lanes, unknown and dynamic paths, changed reach while waiting, and Cargo dependencies; an absent or incomplete proof must continue to wait.

## Conservative Repair and Verification

A concurrent peer removed both calls to the absent scope producer and their ignored callbacks; the guarded local source edit aborted on seeing that change. Both call sites retain `waitForHealthyTreeV1` and its operation, paths, cancellation and inherited marker behavior. The wait still applies its existing fix-path exception, bounded timeout, and all other lane deferrals; no unproven scope removes a lane. Snapshot capture's existing used-file and directory scope is unchanged.

Added a narrow snapshot-door integration test with the real health wait: an unrelated TypeScript break defers a Cargo snapshot until the record heals, before capture starts. `repo tools exec --light bun -- test ./…/snapshot/🧪️tests/🟦️.ts -t 'root snapshot waits for'` passed both tests (2 passed, 0 failed); `repo tools list` now exits 0. Scoped exemptions remain unimplemented pending reliable runtime reach authority and proof filtering.
