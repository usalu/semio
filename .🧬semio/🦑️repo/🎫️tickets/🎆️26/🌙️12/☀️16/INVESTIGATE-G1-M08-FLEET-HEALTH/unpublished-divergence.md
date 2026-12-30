# Divergent Unpublished Versions

Read-only textual comparison with this still-catching-up checkout. Counts describe lines present only in retained content and only in the current file, respectively; they do not prove semantic loss or justify overwriting the current file.

| Path | Retained digest | Removed from retained | Added to current | Status |
| --- | --- | ---: | ---: | --- |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕insert-zone/⛔dupe/🔣️.mutation.json` | `911f536dae3e710434c9086cdc50d7bb35ccd1eb615142132619b743b85d1292` | 4 | 1 | compared |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕insert-zone/✅apply/🔣️.mutation.json` | `334f5a1c22255569113fda7cb1aad57d528fef77c68207a5b24b18b3ceee1ea0` | 4 | 1 | compared |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔣️.json` | `685800e597188833af910db2826d3a089ce68bf127baab1c0347128b4bae4f5c` | 9 | 0 | compared |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/native_graph.rs` | `a3f56ca659a6803b65160c5bdb6830e73d1d19a77bf8b29f4f2acf2189477419` | 6 | 4 | compared |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/policy.rs` | `c680d6506e91a6014d253a9b1e382339ca2e6abf64b1f8cfd600d8d658b06af0` | 25 | 40 | compared |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock` | `faa8b6d45fc8a6fda193314cafa59e547d4add2c6f1e2f512065be9c5aaf1d83` | 1 | 20 | compared |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs` | `e0e0689995f0d00d2c8359a2baf13558be1bb118e8e59f600a2c8c26440c4c5b` | 4 | 14 | compared |
| `🧰️framework/🔨️modules/🧵️job/🛬️receiving/🎟️work/🦀️.rs` | `6c22b4542c0420f9b30228710cad3f0ddbac223b2414aad52da380f304925d6b` | 8 | 33 | compared |
| `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs` | `287d1ce91a695d5435cb3de5a6952621f87953249b55f64bbe5dd1b8b87073b0` | 9 | 3 | compared |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🪟️facade/🦀️.rs` | `3ad4fd24c00d56fa41bd17748f7f864c4c6d51783bc8ec6a88ccf174a0f39e17` | 4 | 1 | compared |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🧪️tests/🦀️.rs` | `63d0e312d1f18ec911df5e990a4010eaecd2f7dd2c659b8007985a09e0f9fc4d` | 1 | 1 | compared |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/🦀️.rs` | `6f17a29d1dc1ae667e644475138f97fa30b816f122544fa9c43284a99accfff5` | 3 | 3 | compared |


## Semantic Triage

The retained native-decoding protocol version has a `retryable_without_semantic_custody` witness, an authentication check for that witness, and a `recovery-child.rs` test module; the current local version lacks these specific pieces. The retained receiving context also returns a settlement error for an untyped operation in a branch where the current version records a settlement refusal, and the receiving operation types were refactored. These changes require domain-level reconciliation and tests; textual differences do not determine which behavior is correct. The two missing hashes for historical `recovery-child.rs` are especially relevant to that assessment.

Other changes include an evolved warden admission calculation and a graph-module split, so copying a retained file over the current version could undo newer work. The group test, facade, and serve-command differences include type paths, reexports, and a refactoring, respectively; no semantic equivalence is asserted. The mutation-union omission has a failing Ajv regression documented separately.


The current `🌱️value/🛬️decode/🏭️construction/📦️effect/🧪️tests/retained-outcome.rs` has five calls to `retryable_without_semantic_custody()`, while the current local native-decoding protocol source lacks that method and the retained version defines it. This is a concrete cross-file inconsistency in the current snapshot; compilation has not yet been run to determine whether another implementation supplies the method. Verify after convergence with the owning Rust test and the corresponding fixture, and reconcile the retained witness and newer changes together.

At 19:31 a read-only server comparison found the native-decoding protocol source, retained-outcome test, and recovery-child test byte-identical between g1-server and this worker. The protocol has no occurrence of the witness method; retained-outcome contains five. The focused `repo test-file --dry-run` refused the test path because two Cargo targets include it, so no compilation result was obtained. Select the intended integration target explicitly through a safe, isolated repo test route after replication; do not run the shared-tree Cargo preflight that previously proposed generating source.

The protocol crate root is an unambiguous `repo test-file` target: its dry run selected `cargo-test` for package `semio-framework-value-native-receiver-protocol`, `--lib`, with a 900-second execution budget. This is a candidate route for testing the including crate, not evidence that the ambiguous integration target is covered or that its Cargo preflight cannot generate on the live tree. Inspect and run only when its source-isolation guarantees are verified and the worker has capacity.

The protocol crate root has an explicit `#[cfg(test)]` / `#[path=...retained-outcome.rs] mod retained_outcome_tests`, so its `--lib` test target includes those five call sites. The dry-run target selection is therefore relevant to the inconsistent code. Execution and its source-isolation guarantees remain unverified.
