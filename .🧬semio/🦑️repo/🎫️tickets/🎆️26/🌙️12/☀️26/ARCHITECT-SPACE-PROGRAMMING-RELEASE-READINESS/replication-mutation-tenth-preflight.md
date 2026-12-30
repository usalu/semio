# Tenth release replication mutation preflight

Read-only inspection of frozen `da1347aa9359` recursively followed 23 literal module paths from `📡️replication/🎮️mutation/🦀️.rs`: all those paths and their literal includes exist. A bounded scan of direct `semio_*::` references against its manifest had no actual undeclared crate; its sole apparent mismatch was documentation.

The wider mutation subtree has two unit-test files with literal fixture paths that resolve to absent siblings: `📒️blob-ledger/🧪️tests/🔬️unit/🦀️.rs:6` and `🧯️blob-limits/🧪️tests/🔬️unit/🦀️.rs:5`. They are not mounted by this root and are not demonstrated descriptor blockers. The previous a94 frozen capture was unavailable for a field-by-field delta. This was not a compiler or exhaustive constructor/type check; no source was changed.

## Fixture path repair

Both canonical language-neutral fixtures already existed under each owner’s `🧪️tests/🧫️fixtures`; the Rust unit tests were one directory too high. Their `include_str!` references now use `../🧫️fixtures/🔣️.json` and both resolve to the original shared data, without duplication. The independent SQLite JSON reader validated 35 ledger steps and 10 admission cases and the resolved Rust paths (receipt `20261228T140631938Z-14428-04sq5q`). The existing Bun/Ajv and TypeScript blob-limits suite passed all 13 tests and 19 assertions (receipt `20261228T140614484Z-13681-9rn3bg`). No Rust build was run.
