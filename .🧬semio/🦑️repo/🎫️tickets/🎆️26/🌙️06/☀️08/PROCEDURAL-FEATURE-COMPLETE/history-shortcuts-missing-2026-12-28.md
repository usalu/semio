# Missing history-shortcuts module, 2026-12-28

The current live renderer has four imports of `ShellHelpers/🌳️tree-windows/history-shortcuts`, but no such file and no definitions of the four required exports anywhere in the searched framework and product TypeScript tree:

- `HistoryBodyScopeContext`: `tree-windows/🟦️.tsx:574` scopes the framework history panel.
- `HistoryShortcutSettingsContext`: `ShellHost/🟦️.tsx:371` supplies focused controller and keybinding overrides.
- `historyActionVerbV1`: `Interpreter/🧱️node-tree/🟦️.tsx:232` excludes history controls from row activation.
- `useHistoryShortcutV1`: `Interpreter/🔤️display-views/🟦️.tsx:62` supplies a rendered control's shortcut.

The current tree-windows entry is shared WIP (`git status --short` showed `MM`); no active path claim was listed. Replica status showed 815 incoming files at inspection. `engine/🧪️tests/⌨️history-key-route/🟦️.ts` covers default/overridden chords and focus routing with a third-party keyboard oracle, but does not define the missing contexts or hook. There is no single canonical alternate module to redirect the imports to. Recreating the implementation requires its owner and full UI semantics to be established, so no source was changed.
