ready to land: /Users/ueli/semio-wave-sp/1203/IM2/stage

Stacked on IM1 (queue `IM2 <stage> IM1`). 15 files, 12 bases.

## What changed
- Receipt computed, not pinned: {version,kind,wire,wireSha256,proof}; the parent checks the carried wire digest and the child's envelope against its own projected wire (policy, capabilities, deadline <= parent). No pinned policy/deadline/capabilities, no tolerance, no clock read: deadlines are tolerance-free by construction (pure function of two wires). Bilingual en/de refusals in the schema.
- Pressure budgets derived from Policy (maximumNamespaceBytes, allocationUnitBytes) and shares in the fixture (parent 9/16, child 1/4, refused 15/16); the refused demand stays below the steady namespace limit so the capacity refusal (not the namespace-limit one) is what fires.
- Malformed watcher directory is its own isolated test; refusals run last so one refusal closes only its own fixture.
- Independent oracle: purpose/tests/py (stdlib replay) recomputes budgets, capacity laws and 18 envelope verdicts; the pure test compares against it.
- Teardown after the intended closing refusal (coordinator decision: the capacity refusal keeps closing the pool root):
  - routing admission: new `acceptedPhysicalCleanupControlV1(token)` issues the one control of an accepted cleanup phase, rooted beneath the Original (`cleanupRoot` scope); `admit`/`track` stop at a cleanup root, so a closed first-failure scope never refuses a teardown accepted before any effect. Re-exported with `withAcceptedPhysicalCleanupOperationV1` from the TS routing package.
  - fixture `privatePool` enrols its whole lifetime with `withAcceptedPhysicalCleanupV1` (reserve 20 s) and runs the physical teardown as an accepted cleanup operation with that control; the namespace shard image directories (`dirname(lease.nativeDirectory)`, funded child images) are retired and `repository:nx-namespace` allocations are owned by the pool teardown.
- Body budgets of the three fixture tests and the child purpose test are load-stretched (`stretchedBudgetMillisecondsV1`, pressure 180 s: fixture boot alone is 75-97 s under fleet load).

## Overlay results (one overlay, nice 10, host load 20-40)
- Nx graph tests file, all six isolated tests (forged pool, expired reentry, funds isolated pool, pressure, watcher, malformed): 1 passed, 0 failed (457 s wall incl. capacity wait).
- Purpose pure tests, store test, routing retry-after-tracked-failure, canonical cleanup, native cleanup command: all passed.
- `repo typecheck` is not valid for overlay paths; syntax checked with `bun build --no-bundle` on every staged .ts (0 errors). The train's land typecheck is the first type verdict for the routing/package re-export lines.

## Not in this stage
- Graph publication tests (`🕸️graph/📤️publication/🧪️tests/🟦️.ts`, 5 pass 3 fail in the overlay): "Input manifest does not match the admitted key / Eingabemanifest stimmt nicht mit dem zugelassenen Schlüssel überein" (stale source manifest and rollback) plus "original stage continuation refused". Left to a separate lane as instructed; unrelated to the receipt and teardown change.
