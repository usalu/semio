# Rust Test File Ownership Routing

## Proposed ownership index

Build the source-to-owner index from Repo's existing Cargo target and source-admission plans. Ask the same source walker used to seal a compiler invocation for each test-enabled target's consumed modules. Store those edges by source cut, target, resolved features, `cfg(test)` and toolchain. Resolve a file to its exact test-enabled target and manifest while the cut is held. When a file has several owners, make the route enumerate the valid owner choices or require an explicit target. Carry that target into the guarded invocation and check that its test-module inventory actually contains the selected file.

The compact acceptance case should use two adjacent library packages. Mount the target file through a nested `#[path]` module in one package, let the other package report successful unrelated tests, then move the first module behind a feature. Compare the selected owner and executed tests against Cargo itself in each feature configuration. The zero-test guard covers the observed false pass today. An ownership index also catches wrong-package invocations with a nonzero test count.

## Reproduction

`repo test-file` selects `semio-s-plugin-norm-app-surface-edit-rules` for `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/✏️edit-rules/🎮️commands/🧪️tests/🦀️.rs`, although the actual test suite is mounted by `semio-s-plugin-norm-app-surface-live-core`: its library mounts `✏️edit-rules/🎮️commands/🦀️.rs` using `#[path]`, which mounts the test file using `#[cfg(test)]` and `#[path]`.

The resolver in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🟦️.ts` recognizes direct test-only library modules and direct unconditional integration-test modules, then falls back to the nearest manifest. Its candidate index only records direct path references from each library root, and sibling discovery in `🔬️test-file/🟦️.ts` searches at most two ancestor domains that themselves contain manifests. Neither step discovers this sibling crate through the intermediate module.

A sound general repair requires indexing actual test-enabled Cargo target module closures, including intermediate modules and their Rust path resolution, while rejecting unsupported conditional metadata and preserving ambiguous-owner refusal. Candidate discovery must include all relevant workspace members or a source-bound reverse index; simply broadening the existing regular expression or trusting the nearest manifest can silently claim the wrong crate. The existing Rust module graph retains lexical scope and denied participation, but its source membership contract and conditional metadata need integration with test-enabled Cargo semantics before it can establish this ownership. A workspace-wide traversal also needs a measured dry-run budget on the large tree.

No routing code was changed: the narrow fix cannot be validated soundly using the current direct-module mechanism. Run the actual test through the explicitly known `semio-s-plugin-norm-app-surface-live-core` Cargo library target in the meantime.

## Zero-Test Verdict Guard

The Cargo result parser already counts executed passing and failing tests. The generic empty-run guard only recognized JavaScript test declarations, so Rust zero-test results passed. Cargo routes now fail when their parsed result has zero passed and zero failed tests, including ignored-only results. A schema-validated neutral corpus checks the verdict against SQLite. This guard does not establish that a nonzero test count came from the requested source file; cfg-aware transitive ownership remains unresolved.
