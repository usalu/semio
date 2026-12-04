# Descriptor Completion Evidence

Managed descriptor prerequisite calls now emit JSON records through the existing report callback. A generated UUID correlates `started` and `complete` for one invocation; completion includes `built` when this invocation published and `fresh` when inspection found another publication current. Completion is emitted only after the publisher and outer cache custody return successfully. Failed or cancelled operations have no completion record.

This is evidence of that completed attempt, not a durable freshness guarantee, source-cut identity, or exclusive FEM iterate ownership. A running producer started before this change cannot emit the new record. The current workspace still requires a fresh authoritative inspection before use.

The focused prerequisite suite passed 19 tests. Its language-neutral completion cases compare outcomes with SQLite, cover a competing publisher and a final failure, and exercise the real entry-point wrapper with simulated custody settlement. The repository typecheck did not complete: it remained at source snapshot capture and was cancelled to avoid a heavy workspace operation.

## Combined Descriptor Tests

The request fixture now passes the actual selected pin and release selection into the extracted driver, checks both mode-specific prerequisite paths and their source root before compiler-store entry, and rejects a different checkout before any pin staging. No production change was needed for these failures. The request and prerequisite suites passed together: 27 tests, 247 assertions.
