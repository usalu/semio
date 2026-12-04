# Plugin Declaration Surface Limit

The snapshot builder ownership fixture was included in both the declaration surface unit tests and the `snapshot_builder_ownership` public integration test of `semio-plugin`. Removing the duplicate unit-test module removes 5,414 bytes from the declaration crate source closure while preserving the public integration test, its Rust fixture and shared language-agnostic corpus. The prior 266,437-byte source total implies 261,023 bytes after removal, below the 262,144-byte boundary.

`repo limits --strict --json` reports no overages; its near warning for 3,400 of 4,000 active lines makes strict mode exit 1. The TypeScript fixture test passed through `repo test-file` (one test, eight assertions), including its independent SQL comparison. Native tests are coordinated by the parent agent.
