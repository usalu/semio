# Evidence close failure propagation

The ticket journey kit now calls `closeWithEvidence` for context closure. Record collection remains best effort: a closed page or failed IndexedDB read does not prevent context closure. Once records were read, an evidence-file write failure is retained, the underlying Chromium context is closed, and the original write failure is rethrown. If closing also fails, the evidence write error remains primary; a close failure without a write failure propagates normally.

The helper is ticket-local, has an explicit TypeScript declaration and introduces no product dependency. `static-gate-followup.test.mjs` now calls the actual helper with injected ENOSPC, read failure, close failure, and simultaneous write/close failure; it asserts ordering, closure and exact error identity. All six follow-up tests pass. Bun transpilation of `journey-kit.ts` passes. No browser, filesystem-full simulation, product, waiter or release change was made.
