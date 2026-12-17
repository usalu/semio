# BIM original-read dependency

The a8d7 component compilation reported E0432 in the `semio-plugin-decl-original-read` crate: its included original-authority source imports `ArtifactToolRegistration` from `semio-plugin-decl-tool-records`, but the original-read manifest and root lock entry omitted that dependency. The 90da retained cut had the same omission. Tool-records has no reverse original-read dependency.

The live original-read manifest and the one corresponding Cargo.lock dependency row now declare the existing owner. Independent `@iarna/toml` parsing verified the target crate path exists and the lock contains the dependency once. No native build ran; the tool-records crate has separate independently owned compile fixes pending.
