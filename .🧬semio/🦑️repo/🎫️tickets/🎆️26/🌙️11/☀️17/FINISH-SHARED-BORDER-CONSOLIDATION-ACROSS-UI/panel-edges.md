# Panel edges, resizing and editor lifecycle

## Shared geometry

The browser panel's requested and content widths are now bounded by its host. The fold decision runs again when its requested size changes. Panels and window panes share one resize control. Side handles move the free edge. A centered surface moves both edges. Pointer overshoot clamps at the size limits. Keyboard users can move by one pixel with the arrow keys or ten with Shift, or jump to the minimum and maximum with Home and End. The control exposes a vertical separator, the localized surface name, its size and its limits. A panel with no selected tab uses the tab names.

Native app panels and the dock canvas now reach their host edges. The stack uses one vertical band per column with no intervening gap. Content can still hug its own edge within its slot. The stored drag preference keeps the theme minimum. The rendered panel shrinks to a narrower host and the resize strips stay within its bounds. The padding inside an empty notice remains intentional.

## Ownership and replacement

The input queue now subscribes to the activity of the specific loaded handle. Completion of overlapping requests, opening and retiring editors can wake pending source updates. Cancelled subscribers are removed. A single reload uses the same predecessor-checked batch publication as a group. It captures the current handle before retirement admission and publishes while the predecessor still owns its registry entry. The previous handle is disposed after publication. A stale claim rejects the candidate before retirement. Existing unload tests now mount the shell scope and exercise the retirement tracking and folder references used by the running shell.

See [editor controls](editor-controls.md), [window ownership](window-ownership.md) and [window pane geometry](editor-pane-geometry.md) for connected work.

## Evidence

- Before the fixes, the Chromium test found 24 overflows among 48 combinations of host width and anchor. The component test reproduced missed folding on a size-only change. Eight resize cases failed before the shared accessible handle was introduced.
- [Playwright Chromium](panel-edges.cjs) passed all 48 positions, covering the eight anchors through six widths including collapse and expansion. All eight real pointer drags passed, along with keyboard focus and endpoint checks for panels and panes. The [window suite](editor-pane-browser.cjs) passed five English and German desktop and mobile layouts.
- [UI Vitest selection](vitest-editor-panes.config.ts) passed 364 tests in 33 files. [OS Vitest selection](vitest-panel-lifecycle.config.ts) passed 505 tests in 22 files, including window action scope, tool and utility shortcuts, input ownership, drafts, cancellation, retirement and replacement. The hook tests simulate plugin preparation and capture. The publication tests separately use the activation registry. Test output included duplicate Three.js imports, an unknown layers element and expected rejected dependencies.
- The wider TypeScript check initially found three unresolved publication and activity calls. It subsequently reported zero errors in 1,159 renderer sources. Focused checks passed for [seven UI sources](panel-edge-types.cjs) and [eight lifecycle sources](panel-lifecycle-types.cjs).
- [Tree-sitter](panel-edge-parse.cjs) parsed ten edited Rust files. The repository Cargo test shared_panel_edges_stay_inside_the_host timed out after 300 seconds. A scheduler check found no matching target. The separate [geometry harness](panel-edges.py) waited for a 3,584 MB reservation. I cancelled that isolated wait after finding its runner would not accept a generated executable as a registered tool. The corrected driver has not run. Generated output was removed.

## Limits

Native compilation and runtime behavior are unverified. The Chromium tests mount shared components with representative content. They do not prove every editor, every theme or a live plugin replacement in the full OS. Windows, Linux and devcontainer execution and the wider repository audit remain open.
