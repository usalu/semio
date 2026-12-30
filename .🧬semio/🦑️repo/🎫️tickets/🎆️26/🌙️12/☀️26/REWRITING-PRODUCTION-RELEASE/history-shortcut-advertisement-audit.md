# History shortcut advertisement

React now resolves the History panel's Undo and Redo ARIA shortcut from the same live Settings overrides and `effectiveChordsV1` used by its keyboard fallback, with the established `ariaKeyshortcutsText` formatter. Empty overrides omit the attribute. The projection is limited to the reserved `FRAMEWORK_HISTORY_BODY_KEY` and a button with one Activate action whose controller, version, and Undo/Redo verb match the live shell. Other buttons keep their authored value.

The interpreted tree ordinarily replaces an enabled matching-label child button with a row-label action; its tree data contract has no shortcut property. The History controls alone now retain their original button so its shortcut is exposed. The mounted panel test verifies exactly one Undo button and the original `data-ui-node-key=framework.history.undo.run`. Cached rows include history controller identity, while React context propagates settings updates through cached panel configurations. Generic interpreted buttons also forward their authored shortcut attribute.

Changed files, relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`:

- `🧱️elements/🛠️ShellHelpers/🌳️tree-windows/history-shortcuts.tsx` and `🟦️.tsx`
- `🧱️elements/🏛️ShellHost/🟦️.tsx`
- `🧱️elements/🗣️Interpreter/🟦️.tsx`, `🧷️interpreter-context/🟦️.ts`, `🧱️node-tree/🟦️.tsx`, and `🔤️display-views/🟦️.tsx`
- `🧪️tests/⌨️history-key-route/advertisement.json` and `advertisement.test.ts`

The real button regression was red in `20261228T172408551Z-10067-fiuz7c` (missing attribute); the real panel regression exposed its replacement with a row action. Focused final run `20261228T172931949Z-29460-0004ha` passed 7 tests, 16 assertions, including the language-neutral corpus, jsdom independent DOM inspection, live override/unbinding, other controller and duplicate bindings, and the real mounted panel with a single Undo action, its actual dispatch, and Settings changes against the same cached panel. This is not a full release build or browser acceptance. ShellHost direct import `20261228T172839265Z-26480-2cibtz` is blocked by the separately reported missing `🌐️World3dHost/🖼️last-picture/opening-progress.tsx`.

WGPU is separate and unchanged. Its browser accessibility mirror forwards the Rust guest's static shortcut, while `🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🧰️window-actions-and-commands/🦀️.rs` hardcodes Ctrl or Meta with Z, Shift+Z and Y without consulting overrides. Rewriting's app manifest also declares mod+z and mod+shift+z and is tried before the fallback. Thus WGPU needs an owner-scoped effective binding authority spanning its own dispatch and retained projection; merely copying React's setting into the mirror would misreport actual keys. Its guest Redo string omits accepted Meta+Y at the fallback. No WGPU behavior or static Rust defaults were changed.

The dispatcher tries app shortcuts before the history fallback, so a conflicting binding owned by another action can shadow a history chord; this repair does not infer a conflict-free promise from the settings map.
