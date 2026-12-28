# Colour controls and tree navigation

## What changed

The control tree, theme colours and appearance paints now use the shared ColourPicker. The UI package exports the picker, swatches and colour contracts. English and German label sets cover colour models, channels, harmonies, eyedropper and contrast controls. The palette and channel fields share their edges. The outer popover holds a stationary frame, a separate region scrolls vertically, and harmony and contrast sections fold independently.

The interpreter now uses the UI package's swatches, including its device-local recent choices, instead of a separate implementation and listener set. Its native colour and hex controls share a row. Storage refusal keeps choices in memory. The picker records choices on commit and does not add a colour just because a dialog closed.

Tree search shares the frame and displays an empty-result message as an adjacent cell. Arrow Down uses the tree's keyboard focus calculation before focusing a newly restored row. This avoids waiting for an observer after Escape clears the filter. Mounted search expectations include the expanded section ancestor. The Display test checks actual treeitem and branch controls, all fixture row IDs in order, and the final bottom-anchored section.

## Verification

| Scope | Evidence |
| --- | --- |
| Palette, tree search and keyboard | 25 passing tests in four files |
| Settings publication and chrome panels | 23 passing tests in two files |
| Colour contracts | 17 passing tests in six files with 3,178 assertions |
| Interpreter regression run | 338 passing tests in five files |
| Chromium | Six layouts using pointer and touch at 260, 375 and 1080 CSS pixels in English and German. Verified 16 adjacent swatches, minimum dimensions of 24 and 44 pixels respectively, two open folds, vertical scrolling, viewport containment and a working selection. The scroll area hides horizontal overflow. The overlay measured up to one pixel of extra width. Inspected the German CMYK rendering. |
| TypeScript | 1,142 selected sources in a 7,900-file program. The eight existing diagnostics around utilityGroups and repeatMerges remain. |

The browser check uses a standalone picker with the real translation engine, production components and compiled theme styles. Tree and theme integration checks use jsdom. Vitest reported duplicate Three.js imports in some suites and React act environment warnings in the interpreter run. The temporary screenshot was removed.

## Remaining scope

The interpreter and staged vector arguments retain their native colour input event paths. Their preview, commit, undo and opacity semantics need equivalent coverage before the full picker replaces them. Native renderers and other browser engines were not visually verified here. The repository reported negative memory headroom during this pass. See [window ownership](window-ownership.md) for the unresolved generation checks. This pass does not establish monorepo-wide completion.
