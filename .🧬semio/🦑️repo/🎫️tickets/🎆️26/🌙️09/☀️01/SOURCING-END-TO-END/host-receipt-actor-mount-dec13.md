# Actor Host Receipt Mount

React cut `0e01e41d0e3b` reported E0432 for `semio_framework_actor::host_receipt`, imported by the real plugin job facade. The current actor crate had lost its public module mount, while the canonical wire-turn host-receipt source remained present. Restored that direct path mount alongside the existing typed-operation module; no types, codecs, manifests or lockfiles were recreated.

The mounted production source imports the existing actor `TypedOperationResultToken` and has no target-specific cfg; its serde fixture is test-only. An independent SQLite/static check confirmed the four public job-consumed names. The existing neutral operation/receipt/progress suite passed 54 tests and 153 assertions; scoped limits passed for two files and one unit. No Rust typecheck or Wasm compile was run.
