# Draw browser journey selector fixes (Dec 21)

1. `ui.utilities.group.sync`: CORRECT. Producer is `ShellSync` rendering `<UtilityTree>` with the default id `ui.utilities`, so the group toggle is `ui.utilities.group.sync` (`${id}.group.${entry.id}`, entry id `sync` from `groupUtilityNodesByCategory`). The per-window bar uses `ui.utilities.<windowId>.group.*`, a different tree. The framework time-travel history-session test uses the same id. No change.
2. Command ids: CORRECT. `command-registry/🟦️.tsx` emits `command-<elementKey>-execute` and `command.<elementKey>.arg.<id>`; `stagedArgTreeItem` binds the editor to `<scope>.input`. `elementKey` is the address key with `:` replaced by `.`; for the Draw app it is `app.draw.s.draw.drawing@1/*#editor.<command>`, matching the fixture prefix. The Rust `panel-records` producer is the wgpu target and has no `.input`; the browser runs React. No change.
3. `🎛️commands.test.ts`: FIXED. It used `app.draw.`; it now derives request and expectations from `🔣️.json` `exportCommand`.
4. `artifactPanelAddRow`: KEEP. It is a real negative requirement; the Rust law `drawing_labels_resolve_native_by_default` asserts "Add Path" is absent from the render, and the journey asserts the same in the browser. Schema 📐️.json unchanged and valid.

Tests: test_file on commands, imported-svg, pick and edit-fixture tests: 4/4 pass. typecheck failed on infrastructure ("bounded-native-compiler-output-required"), not on code.
