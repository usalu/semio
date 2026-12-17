# detail-* ready files (diag14)
Land in one step when main reports the browser build finished; re-check each base md5 first.
- detail-diagnostic.new.rs -> 🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🦀️.rs (base md5 in .base.md5)
- detail-owning.new.rs -> ⚠️diagnostic/🧪️tests/owning.rs (adds `mod detail_tests;` from 🪧️details/🦀️.rs)
- detail-targets-tests.new.rs -> ⚠️diagnostic/🧪️tests/📋️targets/🦀️.rs (helpers made pub(crate) for the details tests)
- detail-details-tests.new.rs -> ⚠️diagnostic/🧪️tests/🪧️details/🦀️.rs (new)
- detail-details-fixture.json -> ⚠️diagnostic/🧪️tests/🪧️details/🧫️fixtures/🔣️.json (new)
No manifest or lock change; no new dependency. Re-export `RETAINED_DIAGNOSTIC_NUMBER_BYTES` is only needed by the test (it reaches it through retained::diagnostic::*).
