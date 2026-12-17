# Retained source during bootstrap

An explicit playground source-cut digest now acquires the authenticated existing checkout snapshot's shared hold before the root command's dependency gate, retaining it until dispatch finishes or fails. The entire digest is checked after opening the snapshot. Fresh, retried and received invocation births use the same scope; ordinary source cuts do not acquire a hold. Received overlay invocations keep their existing handling. The early entry and its transitive imports load with workspace aliases blocked.

The focused neutral fixture models collector removability with SQLite and exercises all three births, matching and mismatching digest, missing snapshots, ordinary cuts, and release after bootstrap failure. Pinned Bun: 1 test passed, 27 assertions. This is a scoped simulation, not a live collector test. The existing physical ledger test could not run with the ticket's artifact directory because its generated SQLite path exceeds the repository's 256-character path limit.

Fresh capability discovery occurs before the new scope, leaving a smaller pre-discovery collection window; the observed multi-minute dependency bootstrap is covered.

## Pre-discovery review

The production root script and the production early-entry module each load with all `@semio-tech/` aliases rejected by a Bun resolution hook. Importing the root script does not execute its main branch, so this is an import-graph check, not an end-to-end startup test.

Fresh capability discovery runs before a `ScriptInvocation` exists. The existing authenticated hold requires both its issued caller authority and invocation cancellation signal. A fresh process may also start inside a verified command snapshot whose original workspace differs from its script root (`workspaceCallerV1` resolves that distinction). Moving the hold earlier by treating the script root as authority or inventing an unrelated signal would weaken these guarantees. A safe earlier scope needs an owned, cancellable pre-invocation authority lifecycle and verification that its eventual issued caller matches; that is broader than a small generic callback. No production changes were made in this review.

## Cold dependency admission

The root dependency callback now loads the alias-free early entry. Its admission helper reads the same issued caller authority as the existing entry scope and returns false without loading the received-cut owner when the script root equals the caller repository root. An overlay lazily loads the existing owner, whose invocation-scoped received-cut and dependency checks remain authoritative; a false admission still runs the normal provisioner. The helper shares its lazy owner loader with the overlay retention path.

The language-neutral cold-admission cases cover a fresh command, an admitted received overlay, and an unheld overlay, with SQLite independently calculating import and provision decisions. Pinned Bun ran that fixture and the retained-bootstrap regression: 2 tests passed, 41 assertions. The fixture extracts the production admission function with controlled authority and owner ports; it is not an end-to-end cold filesystem run.

## Current snapshot API

The early entry now resolves the source using `checkoutSnapshotBaseV1(workspace)`, the same canonical base enforced by the current `withExistingCheckoutSnapshotV1`; authentication and the shared generation hold still occur inside that owner before dispatch. The obsolete `checkoutSnapshotBaseOfV1` export is no longer imported. The actual early entry loaded with all workspace aliases blocked.

Five focused cold, retained, and lock-scope files ran: seven tests passed and one failed (112 assertions). The failure is `retained-control.test.ts`: the current production retained-overlay function has a seven-parameter signature and uses `withIssuedResourceControlV1`, while that fixture expects a restricted parent control and chooses its invocation by parameter count. Its misaligned call reaches an uninjected `refuseDevV1`; the other retained-overlay and XLSX lock-scope tests passed.

## Retained control lineage review

The failing restricted-control fixture targets an older `(workspace, invocation, argv, digest, live, parent, body)` shape. The current seventh parameter is `requireClosure`, and passing the fixture's parent as the sixth parameter fails the actual body check. The reported `refuseDevV1` ReferenceError is therefore a fixture-port error, not the production failure itself.

The current prepared-playground entry validates its incoming control, but does not pass it to the retained-overlay functions; those issue a new control from the invocation. This loses any more restrictive parent cancellation or deadline. The actual current root and captured entrypoints supply their bootstrap control, not an already restricted dependencies-store control, and the separate cold successor has no parent-control argument. No current call site proves the fixture's specific store-parent assumption. A sound repair would require defining and threading the intended parent scope across these owners, including the cold successor and resource custody, before changing the test; no production or fixture changes were made by this review.

## Retained parent control repair

The prepared playground now passes its actual issued control to both retained-overlay routes. The retained owner validates that control against the invocation and requests a child loan under it, preserving the parent's deadline and cancellation. Callers without a parent, including the independent cold receiver, continue to create their own issued scope. Snapshot identity, closure checks, and overlay cleanup remain inside the retained loan.

The language-neutral fixture now tests actual issued-control ancestry, deadline bounds, cancellation, hold cleanup and both closure modes, with SQLite as an independent deadline oracle. The prepared replay fixture now checks that the real caller forwards its control; it also needed its outdated emitter-selection port updated to exercise the current production function. Focused pinned Bun run: seven tests passed, 92 assertions. The earlier stale fixture's `ReferenceError` came from its mismatched call signature; the separate production defect was loss of a caller's narrower control.
