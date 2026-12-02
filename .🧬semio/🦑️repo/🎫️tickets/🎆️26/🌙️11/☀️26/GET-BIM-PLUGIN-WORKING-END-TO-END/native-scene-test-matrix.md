# Native Scene Regression Command Matrix

These are source-derived candidate commands, not executed receipts. Run only after the coordinator grants the single Rust lane. `--lib` limits harnesses, not dependency compilation; `--parallelism=1` is the repository ingress control. Use one substring filter per command and confirm **one test actually ran**; do not use `--exact` with these short names. The manifests deliberately name the owning workspace: the root, framework and BIM model lockfiles are distinct. A `--locked` refusal is a result to investigate, not a reason to silently let a shared checkout rewrite its lockfile.

## Retained manifest and handoff

The scanner and handoff regression tests are owned by `semio-ui-world-resources`; the handoff itself remains a public API of `semio-ui-retained-tree-tree`. Both are ordinary `#[cfg(test)]` lib tests.

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path 🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🚚️world-resources/📦️packages/🦀️rust/Cargo.toml --lib -- --test-threads=1
```

The manifest fixture also covers ordered segments and stale window generation. The handoff test asserts paid move, no-copy ownership and invalid identity refusal. The ordinary lib tests do not require requesting the owner's `testkit` feature explicitly. The exact manifest also avoids the stale member selection observed when the framework workspace was named with `-p`. The two expected cases are `borrowed_manifest_checks_owner_extent_order_and_packed_text` and `verified_lane_moves_without_copy_and_returns_displaced_owner`.

The exact package run passed both tests on held snapshot `6ec1c6ba65c2`. Cargo processed 198 units, with one result fetched from the fleet and one unit executed remotely. The scanner's later receipt change and the matching renderer adjustment are in the next check, launched with the exact `semio-renderer-wgpu-ui-engine` manifest and `check --locked --lib`.

## Native WGPU lane owner and candidate generation

`WindowLaneResource` is owned by `semio-ui-wgpu-engine-surface`, not the umbrella `semio-ui-wgpu-engine`:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path 🧰️framework/Cargo.toml -p semio-ui-wgpu-engine-surface --lib accumulated_page_requires_paid_storage_and_verified_content -- --test-threads=1
```

It checks paid storage, authentication and complete content. The WGPU facade owns the focused generation regression:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path 🧰️framework/Cargo.toml -p semio-ui-wgpu-engine --lib resource_generation_rejects_stale_uninitialized_and_closing_windows -- --test-threads=1
```

This test checks missing, zero, stale and closing generations; it admits the currently presented generation and the candidate generation only after its document is present. It does not exercise a live native scene page pump or renderer completion. The facade's dev dependencies include job `testkit`; no explicit feature is required for its own lib tests. `semio-ui-wgpu-engine/testkit` is for downstream external harnesses.

## WGPU shell page switching

The shell test file is path-mounted into the companion lib package `semio-renderer-wgpu-shell-tests-windows-2`, whose workspace is the repository root and whose dependencies already select their testkit features:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path Cargo.toml -p semio-renderer-wgpu-shell-tests-windows-2 --lib window_resource_page_switch_replaces_the_old_key_after_settlement -- --test-threads=1
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path Cargo.toml -p semio-renderer-wgpu-shell-tests-windows-2 --lib closing_a_window_removes_its_resource_pages_and_keeps_shared_body_requests -- --test-threads=1
```

These tests exercise scheduler state, coalescing, and window-scoped retirement. Actual WGPU rendering and page receipt are separately pending. The companion package has a broad dependency closure even for a single filter.

## BIM options aggregate

The path-preserving mirror mounts `📌️panels/🧭️options/🦀️.rs` into `semio-s-artifact-bim-model-dispatch-context`, in the model workspace. Its lib test's declared dev dependencies already select the needed model and plugin testkits:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path ✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml -p semio-s-artifact-bim-model-dispatch-context --lib open_options_share_the_scene_page_node_budget -- --test-threads=1
```

This test uses a 1.6 MB synthetic mesh lane and 96 options and checks the combined document budget; it does not prove Family House browser rendering. No Cargo, build, or test ran during this audit.
