# Durable acknowledgement preflight

The mounted `releaseDocumentBackboneOwnership` previously scheduled durable row deletion and deleted retained envelope records before checking its byte and message ledger. The actual owner red run 20261231T202128826Z-76311-giqy5m demonstrated that a byte-ledger underflow threw yet the exact durable row disappeared after the writer settled.

The release now totals each distinct retained envelope and verifies both ledgers before any durable or in-memory mutation. It then asks the writer to remove and retires the retained records. A closed writer still throws before any in-memory release. The normal duplicate-reference behavior counts a retained envelope once.

The schema-validated language-neutral fixture covers byte and message underflow; the actual writer test proves the exact row, map entry and totals survive refusal, then fixes the totals and successfully releases that same record. A separate actual-owner case covers a closed writer. The full outbox suite passed 23 tests and 85 assertions in 20261231T202203500Z-84768-6y3sap. The independent Python SQLite fixture passed the refusal and later release selection in 20261231T202147917Z-81012-4b1ozd.

This is an exception-safety repair at the existing owner boundary, not a request-identity protocol, a durable acknowledgement receipt, an atomic group parity proof, or a real-browser predecessor-concurrency test.
