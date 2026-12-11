# Rejoined Component Driver Tests

Updated only `plugin/🏗️build/🧩️driver-stages/🧪️tests/🟦️.ts` after the component driver refactor. The dynamically extracted lock-settlement harness now injects the actual `componentSnapshotLockScopeV1`, retaining the selected, jobs, unresolved and failing resolution cases. The source-gate harness supplies the new snapshot-step owner dependency, preserving each declared/requested source, hold, proof and settlement expectation. The source-authority assertion now checks the actual `workspace`, `sourceRoot` and Original invocation together.

The focused test file ran through the ticket's protected `run-rejoined-actor-wire.ts` registered Bun runner: 17 passed, zero failed, 190 assertions. No product source or native build was changed or launched.
