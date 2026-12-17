# Native context retirement import regression

Store retry `20261216T213254825Z-41925-feiu14` exited 101 before tests with E0432/E0433 in `🧵️job/⏱️context/🛬️owned/🦀️.rs` and its parent `🦀️.rs`: both referenced nonexistent crate `semio_framework_value_native_decoding_retirement`. Live and c8 step Cargo manifests were identical, but the c8 files used the existing `semio_framework_value_native_owned::native_decoding::NativeRetirementDecodeControl` reexport instead. The live references now use that same route; no manifest or dependency was changed.

Fixture-first source check failed in `20261216T224215505Z-32326-1dy5ga`. After repair SQLite checked both path references and Python TOML verified the existing dependency in `20261216T224233959Z-32590-maq8xt`. This is a lightweight source and manifest check, not compiled validation. No competing Cargo build was started. The c8 source already contained the correct imports; the failed run compiled the live path.

Retry4, outer session 55218, exited 2 before Rust; the redirected log `🗑️generated/s2/bim-store-replacement-native-retry4.log` contains no managed run ID. Generated source producer `assets-build` failed because `jsdom` was unavailable. The producer reported changed recorded inputs, so its earlier receipt did not establish current output freshness.
