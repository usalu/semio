# Editor pane geometry and visibility

The shared Window now measures its available width after window controls, including when a hidden window appears. Search stays centered in the remaining region. Pane bodies and their toggles meet at the edge, with scrolling between the top and bottom rows. An observer reallocates space when the utility list changes length. Mobile panes take turns. Compact controls retain their accessible names. The compact threshold of 480 CSS pixels is in the shared renderer schema.

Native chip and pane rectangles now share a boundary and clamp to the window. Options, Actions, Search and projection use a common rectangle calculation. Compact chips retain their labels for accessibility.

## Decisions and limits

- The app owns tools and commands. The issuing window owns actions and utilities. See [editor controls](editor-controls.md), [window ownership](window-ownership.md), [pane retirement](pane-retirement.md) and [utility labels](utility-labels.md) for dispatch and lifecycle coverage.
- The existing two-pane rule reserves the maximum Actions width when paired with Options. With centered Search the calculation uses the default rendered Actions width and the current Options width on opposite sides. The compact threshold is independent of the fit calculation.
- The browser harness mounts the real Window with test content. It does not exercise every editor in its full application. Native execution and Windows, Linux and devcontainer verification remain open. No repository-wide completion claim is warranted.

## Verification

- Before the layout changes the Chromium probe reported 38 failures including gaps, offscreen and covered controls. Reducing the utility list to one row exposed two more gaps. The hidden-window test independently failed on the expanded Options label before visibility became a measurement dependency.
- [Browser harness](editor-pane-browser.cjs) passed five English and German desktop and mobile layouts in Playwright Chromium, from 280 × 190 to 1200 × 640. Checks include reveal from hidden, touch, click, Enter, first and last scrolled rows, hit testing, one and 36 utility rows where space allows, repeated resizing and page exceptions. Zero failures.
- [Vitest selection](vitest-editor-panes.config.ts) passed 355 tests in 32 files including shared JSON cases, Ajv schema validation and decimal arithmetic checks. Warnings included duplicate Three.js imports and an unrecognized layers element.
- TypeScript reported zero errors in six selected pane sources and in 1,158 renderer sources. [Tree-sitter](editor-pane-parse.cjs) parsed eight changed Rust sources. Syntax parsing cannot verify compilation or execution.
- The repository Cargo test editor_pane_geometry_matches_shared_window_edges in semio-renderer-wgpu-shell-tests-windows-1 timed out after 300 seconds. The scheduler subsequently showed no matching job and capacity headroom was −1,909 MB. The native test result is unknown.
