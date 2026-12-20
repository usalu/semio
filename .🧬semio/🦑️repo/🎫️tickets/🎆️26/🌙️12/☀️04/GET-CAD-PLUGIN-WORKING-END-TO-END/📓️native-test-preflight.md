# Native CAD test preflight

Read-only inspection found that all literal include paths in the new spatial test tree exist. The two WGPU folder fixture callbacks match `ProgramFixtureDocument` signatures, and both struct literals initialize the new optional hooks under the same native target guard. `JsonReadLimits` uses `u64` for byte and item limits and `usize` for allocation and depth; the inspected test literals infer the correct types. The spatial archive package declares its direct fixture caller and serde dev dependencies. The parent-output and member-entry test constructor calls match their live signatures.

This was a static spot check, not macro expansion, name resolution, typechecking, test execution, or a full audit. No additional proven compiler defect was found, and no source changes or native builds were made.

The requested lock-edge check traced the WGPU folder fixture to `semio-renderer-wgpu-shell-tests-docs-2` in the repository-root workspace (`Cargo.lock`) and unique JSON output first-turn regression to `semio-framework-pack-json-output-receiving` in `🧰️framework` (`🧰️framework/Cargo.lock`). The `semio-framework-dsl-record-receiving-owned` manifest directly declares `semio-framework-value-native-decoding-loan`; both lock stanzas already contain that exact edge. No lockfile edit or build was needed.
