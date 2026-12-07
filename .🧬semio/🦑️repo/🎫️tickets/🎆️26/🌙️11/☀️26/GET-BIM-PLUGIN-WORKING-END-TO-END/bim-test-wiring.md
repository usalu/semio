# BIM Test Wiring Audit (2026-12-05)

No cargo build ran. Changes are by code reading plus `repo limits` and a JSON parse of the fixture.

## Finding: the "unwired" tests are already wired

The hub and flow test sources are compiled as `#[cfg(test)]` modules of their crate libraries. A `[[test]]` entry is neither needed nor wanted: these files use `super::*` and `crate::` items and cannot be separate test crates.

| Source | Wired by | Run by |
|---|---|---|
| `🌎️hub/🧩️compositions/🏙️bim/🧪️tests/🔬️surface/🦀️.rs` | `#[path]` `mod surface_tests` in `🌎️hub/🧩️compositions/🏙️bim/🦀️.rs`, itself `pub mod plugin` of the `semio-hub-bim` lib | `cargo test -p semio-hub-bim --lib`, and so `@semio-tech/bim-plugin:test` |
| `.../🧪️tests/🛂️committed-descriptor/🦀️.rs` | `#[cfg(all(test, not(wasm32)))]` `mod committed_descriptor_tests`, same file; needs `SEMIO_BIM_GUEST_COMPONENT` | same |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/🧪️tests/🔬️unit/🦀️.rs` | `#[path]` `mod tests` in the flow crate `🦀️.rs` | `cargo test -p semio-s-plugin-flow-bim --lib`, and so `@semio-tech/flow-extension-bim-rust:test` |
| `.../🧪️tests/🔬️extension-guest-standalone/🦀️.rs` | `include!` inside `extension_guest` (`#[cfg(test)]`) | same |

This corrects the plan's "unwired" claim (it was correct only for the crate-level `[[test]]` absence). The committed-descriptor test uses `#[async_test]`, not `#[test]`, which is why a `#[test]` grep finds 0.

Other BIM `🧪️tests` folders under the model artifact are owned by their own crates (the `mut-any-N` and `*-tests` families, viewer `[[test]]`s) and were not touched.

Dev-dependencies already present: hub `Cargo.toml` has `semio-plugin` with `artifact-app-testing`, `semio-framework-test-fixtures`, `semio-framework-async-macros`, `semio-plugin-host`, `semio-os-run` (non-wasm32). Flow has `semio-plugin` with `artifact-app-testing` and `async-macros`. The `🌎️hub/Cargo.lock` `semio-hub-bim` entry lists all of them. No new crates, no new lock entries. Fixtures exist: the hub `🧫️fixtures/🛂️committed-descriptor/🔣️.json` and `🧩️extensions/🧪️tests/🧫️fixtures/🔣️.json` (valid JSON, key `bim`). Longest test path: 121 chars.

## Code fixes (API drift found by reading)

Only the flow unit file was stale. File: `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/🧪️tests/🔬️unit/🦀️.rs`.

- `extension_dispose_cold` now takes `&mut StepContext` (`🧰️framework/.../🔌️plugin/🧩️extension/🛬️lifted/🏃️runtime/🦀️.rs:259`). `evaluate_json_wall` called it with no argument and never installed a bundle; the call was removed.
- `extension_invoke(capability, request, cx)` now takes a context and returns `ExtensionInvokeStep`, not bytes. `extension_bundle_extends_flow_and_evaluates` now admits an `OriginalFixtureCaller` (same pattern as the sibling standalone test), passes `&mut cx`, reads `.payload`, then disposes with `extension_dispose_cold(&mut cx)` and retires the caller with its remaining fuel.
- Removed the unused `evaluate_invoke_json` import.

Verified by reading and unchanged: hub surface test (`assert_viewer_never_mutates` with `fixture_identity()` matches the framework's own mutation-fixtures test; `assert_editor_and_viewer_share_dialect`; `create_bim_app`, `create_bim_viewer`, `BIM_MODEL_DOCUMENT_SCHEMA`, `plugin()`, `crate::artifacts::model`), hub committed-descriptor test (`hot_reload_plugin`, `io_router_stats`, `owned_surface_gaps`, `native_identity_issuer`, include_str fixture paths), flow `ColdOwner` deref use, `build_manifest_json`, `evaluate_json`, `flow_extension_topic_contribution`, `ExtensionBundle::{new,extends,contributes_topic,resource_owner,owned_handler}`.

Residual risks (cannot be proven without a compile): the `ExtensionBundle` field access `bundle.manifest.extension_id` through `ManuallyDrop` (auto-deref, expected fine); `Registry: ColdRetire` for `ColdOwner::new(Registry)` (used by sibling code, not located in the `cold` file); whether `extension_dispose_cold` is reachable as `semio_plugin::plugin_runtime::...` (it is, `pub mod plugin_runtime`). The same stale call remains in the sibling flow extensions `📐️brep` (`unit:483`, `standalone:420,502`) and `🖍️draw` (`unit:405`) and `extension_invoke` in `📐️brep` `unit:479`; out of scope for BIM.

## Lock state (light check)

`repo limits` on both manifests reports `OVER` rows of one kind: dev-dependency edges missing from the lock. Flow: `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/Cargo.lock`, e.g. `semio-framework-value -> semio-framework-value-testing-*`. Hub: `🌎️hub/Cargo.lock`, e.g. `semio-s-artifact-bim-model-sheets -> gltf, quick-xml, serde, semio-framework-test-fixtures`. Both reports hit the report limit. With `--locked` these fail. The tool's own fix is `repo cargo --store=shared --configuration=prototype -- generate-lockfile --manifest-path <workspace Cargo.toml>`. That was not run (cargo, and the lock is shared); it is step 0 in the recipe in `bim-untested-owners-plan.md`.
