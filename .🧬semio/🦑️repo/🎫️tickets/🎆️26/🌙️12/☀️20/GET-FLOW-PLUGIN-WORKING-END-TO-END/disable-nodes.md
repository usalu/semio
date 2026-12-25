# Disable a node (2026-12-24)

Rust is **not compiled** and no app was run. Only the focused TypeScript tests listed below ran.

## Design

- State: `$disabled: true` in the `params` of an operator, `call` or cluster node. Existing field, existing `set-node-param` mutation, so it is persisted, shared and undoable. `$` keys are never inputs.
- Command: `patchFlowWidgets {widgetIds, field: "disabled", value: "true"|"false"}` (inspector, context menu) and `nodeGraphEdit` `setNodeParam` key `disabled` (Mod+E, outline, context menu inside a cluster). One command is one undo step.
- Engine (plain walk and retained walk): a disabled node is not dispatched; it answers `{error, source, $fault{code: "disabled"}}`. The existing `source` pass-through carries that answer to every reader unchanged. `try`/`isError`/`errorMessage` do not catch it (like cancellation). In `each`/`filter`/`fold`/`repeat` it does not become an item error.
- Presentation: eval JSON row `disabled: true` with empty `out` and no `error`; node status `disabled`; no node error, no level-row error; muted mark on the canvas (veil, outline, glyph, hover label); outline state `disabled` with Disable/Enable button.
- Limits: sliders, notes, images, variables and the preview/action/export widgets have no `params` and cannot be disabled themselves; they show `disabled` when they read from a disabled node. Disabling a function definition does not disable `call` nodes of it. Dissolving a disabled cluster releases its nodes enabled. No automated test covers the context menu, inspector, canvas marks, or `apply_disabled_field`.
- Mod+E was free in the flow surface. The other agent's declared shortcut list was not in the tree while editing: add `disable` (Mod+E) to it.

## Changed files

Abbreviations: `N` = `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine`, `F` = `…/🔨️modules/🌊️flow`, `H` = `F/🖥️host`, `D` = `…/🔨️modules/♾️infinite/🎲️board`, `DM` = `🧰️framework/🔨️modules/♾️infinite/🎲️board`, `G` = `…/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph`, `E` = `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`.

- `N/🦀️.rs`, `N/⏱️evaluation/🦀️.rs`, `N/⏱️evaluation/🧩️function/🦀️.rs`
- `N/⏱️evaluation/🧪️tests/🧩️functions/{🟦️.ts, 🧫️fixtures/🔣️.json}`
- `F/🌉️bridge/🦀️.rs`
- `H/🧯️error-words/🔣️.json`, `H/🧯️error-words/🧪️tests/🧫️fixtures/🔣️.json`
- `H/🚦️eval-status/{🦀️.rs, status-cases.json}`, `H/🧾️eval-session-state/🦀️.rs`
- `H/🧾️node-facts/🦀️.rs`, `H/🧾️node-facts/🏠️host-glue/🦀️.rs`
- `H/📤️publication/🖼️display/{🦀️.rs, 🧬️scene-evaluation/🔣️.json}`
- `H/✏️host-authoring/📊️evaluation-baseline-and-publication/🦀️.rs`
- `H/⏱️eval-session/🪆️cluster-levels/🦀️.rs`
- `D/🧬️schema/🪟️dag-views-traits-and-facts/🦀️.rs`, `D/🧬️schema/🔌️dag-input-cursor-and-field-helpers/🦀️.rs`, `D/🧬️schema/🎯️dag-input/🔣️.json`
- `D/🚪️io/📝️text/🎯️dag-input/🧪️tests/🧫️fixtures/🔣️.json`
- `D/🔌️ports/➡️directed/🕸️dag/🧭️host/{🪟️wasm-session-and-input-application, 📝️statuses-hits-and-note-editing}/🦀️.rs`
- `DM/🧬️schema/🎯️dag-input/🟦️.ts`, `DM/🚪️io/📝️text/🎯️dag-input/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts`
- `G/🟦️.tsx`, `G/⌨️keymap/{🟦️.ts, 🧫️fixtures/🔣️.json, 🧪️tests/🟦️.test.ts}`, `G/⌨️flow-keys/🟦️.ts`
- `G/♿️outline/{🟦️.tsx, 🧪️tests/🟦️.test.tsx, 🧫️fixtures/🔣️.json}`, `G/🗂️cluster-level/🟦️.ts`
- `E/🎮️commands/🩹️patch-flow-widgets/{🦀️.rs, 🧪️tests/🧫️fixtures/🔤️field-pattern/🔣️.json}`
- `E/🎮️commands/✏️node-graph-edit/🦀️.rs`
- `E/🙈️internal-actions-and-context-menu/🦀️.rs`, `E/📌️panels/🔍️inspection/🦀️.rs`
- `E/🎭️modes/✏️edit/🪟️windows/🌊️main/🦀️.rs`

## Where a compile error is most likely

1. `E/🎭️modes/.../🌊️main/🦀️.rs`: `disabled_marks`, `widget_disabled` (crate `editor-leaves`: `semio_plugin::NodeGraphMark*` paths, `serde_json`); imports of it from the panels crate.
2. `E/🙈️internal-actions-and-context-menu`: `disable_item` closures and `dsl_value!` arguments.
3. `N/⏱️evaluation/🦀️.rs` phase 14 (ownership of `input`/`refused`); the retained laws check that every original is retired.
4. `H/📤️publication/🖼️display`: lifetimes of `answer()`.
5. Exhaustive matches on `NodeEvalStatus` / `DagNodeEvaluationStatus` that grep did not find.

## TypeScript run

Engine functions 57, error words 8, dag-input 5, keymap 43, flow keys 11, outline 7 + 3, cluster level 14 + 2, field pattern. All pass. `G/🟦️.tsx` and the i18n table were not loaded by a test.
Rust cases added but not run: the five `disabled-*` function cases, the status case, the error-words case.
