# FEM command menu "App" tab and 2D keyboard delete (2026-12-10)

## 1. `2d/3d.shell.command-menu`: missing=[App]

Root cause: not a product regression. The "App" category tab holds only the dev-only commands of `buildOsCommands` (`os.recordTutorial` gated by `tutorialRecorderAvailable = Boolean(import.meta.env?.DEV)`, plus `os.introduceApp` / `os.playTutorial`, which FEM does not declare). The coordinator moved the matrix servers to `matrix-v3/serve-prod-react.sh` (`NODE_ENV=production`); the served module now carries `import.meta.env = {"DEV": false, "PROD": true, ...}` (probe `matrix-v3/cm-ctx.mjs`) and `window.__semioInputLedger` (also DEV-gated) is undefined. The remaining categories in the panel are layout, appearance, language, general, artifact, document, history, edit, transfer (probe `matrix-v3/cm-menu-probe.mjs`).

Fix: the check no longer demands the dev-only tab (`matrix-v3/checks-core.mjs`, `shell.command-menu`: Layout, Appearance, Language). Re-run `2d.shell.command-menu`: PASS (`../🗑️generated/cm/1`).

## 2. 2D Delete/Backspace deletes nothing (4 rows)

Evidence (`matrix-v3/cm-del-probe.mjs 2d`): canvas pick works, focus is on the canvas, Delete is routed, and the shell logs `input #10 removeSelection refused: dispatch-failed (user window=fem2d-model) — fem2d.remove-selection.empty`. 3D `del.key-canvas` removes the element with the same probe.

Root cause: the delete keybinding dispatches `removeSelection` with no ids; the live selection is framework-owned state that the reducer must resolve (`remove_selection::with_selection`). `removeSelection` is now in `FEM2D_ONE_SHOT_TOOL_IDS` and runs through `fem2d_one_shot_reduce` -> `fem2d_retained_reduce`, which ignored `interaction` (`_interaction`); only the worker route (`Fem2dRetainedWork::step`) resolved the selection. Inspection buttons pass explicit ids, so they were unaffected. 3D resolves in its shared reducer (`retained-commands` line 190), so it was unaffected.

Fix (Rust): `fem2d_retained_reduce` resolves an idless `RemoveSelection` against `fem2d_interaction_selection_ids(interaction)` for every route; the worker-only special case in `Fem2dRetainedWork::step` is removed.

Law: `a_one_shot_remove_selection_without_ids_removes_the_live_selection` in `✏️editor/🧪️tests/⏱️command-cost/🦀️.rs` (select a node, dispatch idless `RemoveSelection` through the one-shot route, node count drops by one). Run with `cm-remove-selection-test.sh` (private lane C:\t\cm).

Result: `cargo test -p semio-s-artifact-fem-2d-editor --test editor_app one_shot_remove_selection` in lane C:\t\cm (both target and build dir, `build-dir-new-layout=false`): 1 passed, 0 failed (150 filtered out). The lane is deleted. No pre-fix counter-run of the law was made (a peer edit forced a dependency rebuild); the pre-fix defect is evidenced by the browser refusal above.

Browser re-verification of `2d.del.key-canvas`, `key-tree`, `backspace-tree`, `backspace-canvas` needs the republished 2D wasm; the 3D wasm is unaffected (3D rows pass).

Files: `matrix-v3/checks-core.mjs`, `✏️editor/🧾️retained-command-contracts-and-work/🦀️.rs`, `✏️editor/🧪️tests/⏱️command-cost/🦀️.rs` (2D), probes `matrix-v3/cm-menu-probe.mjs`, `cm-ctx.mjs`, `cm-del-probe.mjs`, script `cm-remove-selection-test.sh`.

READY FOR WASM
