# Flow Crate Boundary Split (2026-12-14)

Release acceptance failed with `process.source.boundary-exceeded` for `semio-os-flow-host-session` (263472 B > 262144 B). `semio-os-flow-extensions` (91%) and `semio-os-flow-host-core` (90% bytes, 95% lines) were near the limit. All three were split along their taxonomy folders into crates below 80% of the byte and line limits.

## Sizes (source closure including `#[path]` modules, without `#[cfg(test)]`)

| Crate | Before | After |
| --- | --- | --- |
| semio-os-flow-host-session | 263472 B, 21 files, ~2970 lines | 184572 B (70%), 16 files, 2250 lines (56%) |
| semio-os-flow-host-core | 236315 B, 3809 lines | 182241 B (70%), 20 files, 3059 lines (76%) |
| semio-os-flow-extensions | 237793 B | 100034 B (38%), 7 files, 802 lines |

Largest new crate: `semio-os-flow-extensions-evaluation` 141835 B (54%), 1385 lines (35%).

## New crates (all registered in both workspace `Cargo.toml` files, `📋️build-owners.json`, profile constraints `🔣️.json`, root `Cargo.lock`)

Under `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/`:

- `semio-os-flow-host-preview-status` (`🔭️preview-status`, 15240 B): preview status and progress types.
- `semio-os-flow-host-invocation-publication` (`📤️publication/📡️invocation`, 16885 B): invocation origin work and publication; feature `testkit`.
- `semio-os-flow-host-preview-receiving` (`📥️preview`, 26793 B): completed-preview receiver, now with `resolve(session, address, cx)`.
- `semio-os-flow-host-evaluation-receiving` (`📥️evaluation`, 20505 B): evaluation reply receiver.
- `semio-os-flow-host-errors` (`⚠️errors`, 18713 B), `semio-os-flow-host-ports` (`🔌️ports`, 5871 B), `semio-os-flow-host-widget-size` (`📐️widget-size`, 2845 B): extracted from host-core.
- `semio-os-flow-host-authoring-plans` (`✏️host-authoring/🧭️domain-plans`, 9537 B): layered above host-core.
- `semio-os-flow-host-clusters` (`🌳️host-evaluation-history/🗜️clusters`, 19111 B): `FlowHostClusters` extension trait (`collapse_selection`, `explode_cluster`) for `FlowHost`.

Under `🧩️extensions/🕸️wasm/`:

- `semio-os-flow-extensions-evaluation` (`🧮️evaluation`): request admission and drive, reply custody, input preparation, retained output, jobs, external completion, original-failure projection. `semio-os-flow-extensions` re-exports its API, so every existing `flow_extension_sdk::` consumer is unchanged.

## Changed (main points)

- Session root, `Cargo.toml` and eval-session files: receiving modules removed; the forwarders `next_preview_tessellate_demands` and `resolve_preview_tessellate` removed, replaced by `FlowEvalSession::is_closing`; `neural_cache` public; test-only cache accessors moved into the eval-session-state file.
- Host-core root and modules: errors, ports and widget-size re-exported from the new crates; `domain_plans` and `clusters` modules removed; a few items made `pub` (`raw_dag_snapshot`, `next_synapse_id`, `layout_leaf`, `next_widget_serial`).
- Consumers: host crate root and `Cargo.toml`, laws root and `Cargo.toml`, read-authoring import, facade `semio-os-flow` (receiver re-exports from the new crates and its `Cargo.toml`), actions-a (`FlowHostClusters`), tests of the receiving crates, and the procedural plugin (`🧵️preview-eval/📥️tessellation/🦀️.rs`, now `receiver.next_demands` and `receiver.resolve`).
- 32 tracked `✏️s/**/Cargo.lock` files patched (new package entries, changed dependency lists; dev-only deps filtered).
- Not edited: test fixtures that merely mention crate names (profile and native-build path fixtures, wgpu wasm fixtures).

## Design notes

- Inherent `impl FlowHost` blocks (~2700 lines) must stay in host-core (Rust orphan rule), so only type-only or layered-above parts were extracted; clusters therefore use an extension trait.
- No other crate in the wasm release closure was reported by the admission near-limit warnings (only the three above). `repo limits --all` does not report byte closure; my own closure scan is inflated by include and data files (they are counted separately as `embedded` by the admission), so no further crate was changed.

## Verification (`repo cargo --store=shared --configuration=prototype --parallelism=1 -- check`, one run at a time)

- exit 0: `semio-os-flow-extensions` (compiles `-evaluation`), facade `semio-os-flow` (compiles session, host-core, errors, ports, widget-size, preview-status, invocation-publication, receiving crates, authoring-plans, clusters, host), actions-a, wasm entry `🕸️wasm/📦️packages/🦀️rust`, laws with `--tests`, host-core with `--tests`.
- Test-mode checks of authoring-plans and clusters, and the remaining crates, were aborted by the machine capacity gate (free memory below the 1664 MB cargo needs), not by compile errors; the same code is compiled in non-test mode by the runs above.
- Not run: the full release acceptance job (`accept-release-norms`).

## Verification 2026-12-14
`cargo check --tests` of authoring-plans and clusters: exit 0 after adding cfg(test) imports (first_input_port, first_output_port, retire_flow_mutation). See CARGO-VERIFY-2026-12-14.md.
