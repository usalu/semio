# Sourcing Curation Build Edge Audit

## Finding

The edge is real, but this is not a test-only dependency. The artifact manifest `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/📦️packages/🦀️rust/Cargo.toml:26` places `semio-s-artifact-sourcing-curation-tests` in ordinary `[dependencies]`; its package manifest describes a library and points `[lib]` at its Rust root. `test = false` on the artifact library disables its own library test target, not its normal dependencies. Moving that line to `[dev-dependencies]` or simply deleting it would break the normal artifact build.

The artifact root `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🦀️.rs:33` unconditionally reexports `artifact_kind`, `SourcingApplication`, `artifact`, `definition`, `language_spec`, and `pilot_languages` from the tests-named crate. It also unconditionally reexports its standard, subset, IO, editor and edit-mode module contents and its `preview` window (lines 42, 48, 88, 158, 201 and 215). These are part of the production artifact's public API; wildcard exports mean preserving the full module surface matters, not only the six named symbols.

The tests-named crate's root reexports `artifact_kind` and the application/declaration symbols from `standards::v1::artifact_items_7` and `artifact_items_8`. Its `🪞️mirror/🦀️.rs` mounts production source files unconditionally: the v1 standard, any subset, IO declaration, editor component, artifact panel, edit mode and preview window. For example, the standard source defines the standard and artifact declarations, and the editor component defines `SourcingCurationApp`; the edit-mode source defines `definition` and `layout`. The crate is thus a production implementation owner with an inaccurate tests name and location, not merely a test harness.

## Compiled fixtures versus gated tests

Being under a path named `🧪️tests/🔬️unit` does not itself configure Rust conditional compilation. The mirror and its unconditionally mounted production components compile as a dependency in a normal build. The mirror has explicit `#[cfg(test)]` on its example, inference, entries, artifact-panel and viewer test modules; those modules are excluded when Cargo compiles this crate as an ordinary dependency. Its manifest similarly puts the fixture-reader, serde and other test support under `[dev-dependencies]`. This source inspection does not establish final wasm byte retention or size, which depends on linking and optimization. The examples crate is independently a normal artifact dependency; the demo session's `PRIMARY_TEXT` uses `include_str!`, which is production example data, while the mirror's example test module is test-gated. Do not equate example/fixture data compilation with test harness execution.

## Smallest durable boundary

Move the production-owned root and mirror wiring to a domain-named production component crate at an appropriate non-test path, retaining the same source mounts, dependency direction, exported paths and declarations. Change the artifact's normal dependency and reexports to that component. Leave actual test modules and test-only support in the tests package, which should depend on the production component for its subject; preserve the test harness and its original source paths where possible. Update workspace/package and script references coherently. This is a proposed ownership split, not a validated patch: inspect references and crate-local `crate::` paths when moving the mirror, and check the full public surface and normal wasm graph plus existing relevant tests after implementation. Avoid merely gating the current crate or relocating its dependency: production code depends on it.

No build or tests were run; this is a bounded source audit and did not disturb the active compile.
