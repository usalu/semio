# Mobile editor panel selection

## Browser

The earlier narrow sheet test passed a string where the panel requires a React component. The typed fixture now uses the real Layers icon. The warning about a custom layers element disappeared.

The [mobile tab cases](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📐️Layout/🧪️tests/🧩️component/mobile-tabs.json) put tabs out of display order. Before the fix the sheet opened Inspect even though Command was first visually. It also sent the initial request twice under Strict Mode. With no supplied path it kept overriding internal changes. All four sheet tests now pass, including the case that previously lost keyboard focus when folding the panel.

Desktop and mobile share the path and branch memory updates. A supplied value controls the selection. A change callback alone can observe internal navigation. The sheet selects by remembered child, then display order. Pressing an active descendant collapses that branch. Pressing the selected root can fold the sheet through the shell's visibility event. Focus returns to a connected opener when it was inside the closing panel.

## Native

The old chip loop stopped when another label did not fit. It rendered only the top level and inset the content on every side. The updated implementation draws a row per visible level, with touching cells and a shared bottom edge. The body starts at the last edge. Compact rows retain labels in the control metadata and include a next-page control when necessary. The last page returns to the first. Page focus follows the consumed control. Branch presses update selection and memory, while a second root press closes the sheet.

The [SQLite check](mobile-panel.py) validated default and remembered selection, four page partitions and three focus cases. The [parser](native-search-parse.cjs) accepted 49 Rust files. The isolated Rust model passed navigation and 1,024 page cycles. It does not exercise drawing or a physical touch device. The [linked navigation](native-navigation.md) build is being retried. The separate [utility harness](utility-lifetime.md) passed.

## Other integration issues

- Removed a repeated declaration for the empty conflicts label.
- The browser picture tracker and document shell disagreed on store lifetime and the arguments for the visible document. The tracker now uses the shell store and accepts a nullable document. Revision capture checks the attachment's library key and owner. A duplicate target prevents an arbitrary selection. Replacement is refused when the browser attachment is ambiguous. The [ownership cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️spawned-program/🧪️tests/🧫️fixtures/library-attachment.json) ran with SQLite as part of three passing Bun tests and 57 assertions. A full live preview capture was not verified.
- A paint transform now retains its checked image data before deferred decoding. The existing gl-matrix and fixture tests passed four cases with 13 assertions.
- The [renderer selection](vitest-editor-targets.config.ts) passed 965 tests in 48 files. The [pane selection](vitest-editor-panes.config.ts) passed 385 tests in 36 files. The [layout selection](vitest-layout-sizes.config.ts) passed 41 tests in four files. The [renderer type check](activation-types.cjs) reported zero errors across 1,260 selected sources from 8,278 files. The [focused type check](editor-pane-types.cjs) reported zero errors in 12 selected sources. Duplicate Three.js warnings remain.

## Remaining verification

Linked native compilation, native rendering and input, the full editor catalogue and the cross-platform matrix remain open.
