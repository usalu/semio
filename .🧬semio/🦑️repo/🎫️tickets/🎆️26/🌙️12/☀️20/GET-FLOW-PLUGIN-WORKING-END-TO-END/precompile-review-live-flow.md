# 🔍️ Precompile review: live preview, held values, provisional marks, FLOW side (2026-12-22)

Read-only compile review plus static scripts (module and include paths, Cargo dependencies, `semio_*` use against manifests, struct literal fields). No cargo run.

## Read
`🔗️artifact-nodes/🫧️ephemeral`, flow `🧬️schema` with package re-export, `🪆️composed-source` (assembly, node, field), `🧵️retained` (lib, evaluation, job, preview geometry, resolve diff), `📤️host-only-retained-route`, `🔺️preview-tessellate-route`, `👥️presence` with schemas, main window config with schemas, main window, preview window, `flow-play-app` (diff and poll/render), crate `🖼️preview` with tests.

## Fixed
- `👥️presence/♻️retirement/🧪️tests/🔬️unit/🦀️.rs`: `FlowPresence` literal lacked `held_rows` (added as empty).

No other definite error found.

## Uncertain, not changed
- Nothing is compiled: trait signatures and framework items (`semio_plugin` re-exports, clipboard trait methods, derive expansions) were checked by name and spot signatures only.
- `FlowEvaluationJobWork::held_presence` records `memory.published_rows` before the step result is committed; if the turn is refused afterwards, the same rows are not published again (behaviour, not a compile error).
- `FlowMainWindowConfig` has no per-field decode default: a config persisted before `clusterViewJson`, `previewDisplay`, `previewQuality` does not decode. Acceptable on a greenfield repo.
- `with_evaluation` (main window) strips every trailing `}` of `capabilitiesJson`; correct only while that JSON stays flat (it is today).
- Not read line by line: the `flow-play-app` routing arms for artifact access, `🔎️wire` tests, composed-source node laws beyond the changed signatures, viewer crate.
