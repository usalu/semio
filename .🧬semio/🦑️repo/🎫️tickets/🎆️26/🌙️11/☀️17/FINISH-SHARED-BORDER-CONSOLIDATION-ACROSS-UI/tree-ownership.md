# Tree interaction ownership

## Decisions

Each tree owns its row navigation, selection and hover marks, rename shortcuts and drag-action sweep. Embedded editors retain an independent tab stop. A matching authored ID in another editor cannot supply a local focus or selection target. This local lookup does not guarantee globally unique DOM IDs.

One focus observer now handles replacement rows and virtual navigation. It waits for the requested position in the owning window even if the previous row disappears. New focus or pointer input cancels a pending seek so a delayed render cannot pull the user back.

TreeItem owns expansion across sorting changes. Sortable and ordinary rows use the same expansion hook and item key convention. The sortable view receives the click handler, pointer callbacks, focus path and expansion state. Sorting no longer changes the number of React hooks on a mounted item. A parent can control expansion or leave it to the row or tree provider. The drag implementation remains specific to sortable rows.

## Verification

- The language-neutral ownership fixture and branch layout matrix drive 18 Vitest cases using Testing Library. Before the fixes, nine isolation cases failed. Four additional cases exposed dropped click callbacks and a hook-order error when sorting changed. The matrix checks ordinary and property layouts, controlled expansion and local state retention.
- [Shared UI selection](vitest-tree-ownership.config.ts) passed 497 tests in 44 files, including all 18 cases.
- [Editor selection](vitest-editor-rosters.config.ts) passed 771 tests in 41 files.
- [TypeScript check](tree-ownership-types.cjs) reported zero diagnostics in 12 selected sources. This check covers the changed TypeScript sources only.
- React act environment and multiple Three.js instance warnings remain in the test output.

## Remaining scope

The results cover the shared React tree and selected editor and chrome suites. They do not establish that every editor or plugin routes tools and commands at app scope and actions and utilities at window scope, or that every screen has correct shared borders. Full native execution, platform and browser coverage and the remaining repository audit are outstanding. See [panel keyboard behavior](panel-keyboard.md), [compact geometry](compact-tabs.md) and [native verification limits](native-run-scope.md).
