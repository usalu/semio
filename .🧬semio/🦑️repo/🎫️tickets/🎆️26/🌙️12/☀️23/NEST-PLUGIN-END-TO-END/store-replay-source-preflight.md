# Store replay source preflight

The backbone declared three absent modules: `replay-large-source.rs`, `replay-source.rs`, and `replay-ordinary.rs`. A scan of Rust, TOML and JSON files in the framework and plugins found no production consumer; no matching files were present when checked. Their production declarations were removed.

The preserved store test `parent_replay_probe_returns_original_loan_and_never_issues_unqualified_coverage` in `store/🧪️tests/🌈️bin-03/🔬️unit/📸️group-envelope-read-canonical-revision-and-remote-ingest-laws/🦀️.rs` still refers to these missing test APIs: `ReplayLargeFrameSource::{new,append,seal,view,take_retirement,terminal_is_empty}` and `ReplayOrdinaryAdmission::{admit,ready,advance,retire}`. Its fixture is `parent-replay-probe.json` adjacent to that test. The test is not repaired or removed and cannot compile until an owner restores the intended source and linkage. No replay authority behavior was invented.

The ticket's Rust source-closure preflight ran for the store with WASI configuration: 85 crates read, zero refused. This is a read-only source-closure check, not a test build, and does not typecheck the preserved test.
