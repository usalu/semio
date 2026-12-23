# 🔎️ Precompile review of the core Flow crates (2026-12-22)

Source reading only. No build, no test run; nothing here is compiler-verified.
Scope: neural engine and evaluation, board DAG (model, graph, host), flow host, artifact nodes, operators (with the registry, catalogue and bridge they mount), drawing, facade package.

## Fixed

Callers of the new `Widget::Cluster.params` field (procedural 2d/3d, procedural generation sqlite, the dev composition test):
- missing field in literals and in patterns without `..`.

Neural engine (`🧠️neural/⚙️engine`):
- `📦️packages/🦀️rust/Cargo.toml`: missing dev-dependency `semio-framework-value-ordered`.
- unit tests: `.unwrap()` on an `Err(Invocation)` without `Debug` (three places); a test still expected `EvalError::HeterogeneousList`.

Board DAG (`🕸️dag`):
- `🗃️model`: re-export of a removed function (`dag_label_compact_paint_px`).
- `🕸️graph/🪟️view-and-selection`: `u32` viewport passed where `(f64, f64)` is taken.
- `🗂️spatial-index`: unused `mut`.
- Runtime: three places assumed engine node id = index + 1, which incremental sync breaks (`set_node_statuses`, node selection source, `IdentityCursor`).

Flow host (`🌊️flow/🖥️host`):
- `📥️evaluation-source` Cargo.toml: missing `semio-os-flow-operators`.
- `🎞️session`: `flow_extension_changes` not imported.
- `🔌️ports` tests: three `from_json_str` calls without `JsonMemberPolicy`.
- `🧾️node-facts/🏠️host-glue`: a cloned `SharedOwner` was dropped, which asserts at runtime.
- `📤️publication/🎟️session/🧵️work`: call of the removed `claim_live_drawings`.

No errors found in artifact nodes, operators, registry composition, drawing or the facade.

## Doubtful

- Procedural generation (2d/3d) persists no cluster `params`: its DSL twin `WidgetDsl::Cluster` and the mounted snapshot owners carry only id, name, tree and flow, so decoding now yields empty `params` (the function mode of a cluster is lost there). The in-memory copy functions keep them.
- The mapped evaluation job keeps the default `next_step_demand` / `next_step_work_demand`, which refuse; no engine caller seen.
- `Cargo.lock` may not list every new dependency edge added above; a `--locked` build would then fail.

## Not read, or only lightly

- TypeScript twins; `⏱️evaluation/🌊️wave` internals (signatures only).
- DAG: `🔬️interaction-records`, `📓️graph-edit-rows`, `🎚️graph-state-interaction-impl`, `📓️graph-state-journal-and-hits`, `🖱️hover-rect`, `📐️content-bounds`, `🧮️projection-and-geometry-census`, `🪟️wasm-session`; modified `dag-unit` tests by diff and imports only.
- Flow host: `📥️evaluation-source` receive and read tests, `📤️publication` test edits; the plugin's `🪆️composed-source` beyond its `📥️field` caller.
- Drawing: the modified drawing-kernel tests; artifact-nodes fixtures were parsed, not matched against the types.
- Other changed files under `🌊️flow` outside the listed scope (artifacts, wasm, extensions, preview), except the extension manifest schema.
