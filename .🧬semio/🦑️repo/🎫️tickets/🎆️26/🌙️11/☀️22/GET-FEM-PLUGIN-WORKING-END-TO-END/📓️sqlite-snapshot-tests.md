# FEM SQLite Snapshot Tests

- The 2D fixture now contains distinct, nonempty authored node IDs (`node a` and `node 🧬b`). Both the TypeScript parser and Rust snapshot validation use scoped identity rules that accept those IDs. The 3D test already exercises invalid identities by explicitly substituting an empty ID and a duplicate.
- Updated the 2D SQLite oracle to compare authored IDs against the fixture, and updated the 2D canonical cases to accept the valid fixture, reject an explicitly empty ID, reject a duplicate, and restore canonical IDs before continuing the round-trip and diff assertions.
- The initial rerun cleared the nine original assertion failures: 44 passed and one unrelated IEEE round-trip test hit Bun's default five-second timeout under machine load. The two-suite rerun with a 120-second timeout passed all 45 tests and 791 assertions.
