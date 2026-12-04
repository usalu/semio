# Cargo Local Cost Timing

A refused compiler attempt previously measured the entire retry settlement, including fleet offload and waiting, as local compile time. The fleet share path also recorded that duration as the local slot cost. A late successful remote result could recall local provenance and be marked incremental.

The local cost now records only a successful compiler attempt with a monotonic clock. Unknown local cost leaves learned admission and fleet costs unchanged; fleet uploads carry the existing zero unknown value. Provenance and incremental-session marking require a successful local attempt. Miss and failure events retain their existing elapsed time and outcome behavior.

Validation: `repo tools exec --light --cwd=<ticket>/🗑️generated bun -- test <absolute-unit-cache>/🧪️tests/🔁️refused-unit/🟦️.ts`: 10 passed, 0 failed, 52 assertions, including SQLite duration oracle and unknown fleet cost preservation. The larger fleet integration test stopped before running because its scratch Cargo workspace was inside the checkout; it was not retried because it performs real builds. `repo test-file` and `repo typecheck` were stopped during source snapshot capture to avoid redundant work during active V11 builds; no typecheck result is claimed.
