# Layout Editor Inventory and Violations

Paths are relative to `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`.

## Inventory
- Mode `edit` (`🎭️modes/✏️edit/🦀️.rs`): it declares no tools. The default layout is a Blueprint and Preview split.
- Window `layout-blueprint` (Canvas2d) has utilities `[select, transform]` and default options. Window `layout-preview` (Canvas2d) has no utilities.
- Panels: document tree (`📌️panels/🗿️artifact`), catalogue, preflight, inspection. All of them read the Blueprint window config to find the active page.
- Window config `LayoutWindowConfig { active_page_id, active_utility, camera }` is shared by Blueprint and Preview.
- Commands: 28 rows in `LayoutCommand` (`🦀️.rs`). The manifest is in `🧱️create-layout-app/🦀️.rs`.
- Renderers: no layout-specific React component exists. Hosts render Canvas2d JSON layers generically.

## Violations
1. `select` is declared as a window utility, but selection is app-wide (broadcast). It must be an app tool.
2. `transform` is declared as a window utility, but it is a tool machine that writes the shared document. It must be an app tool.
3. `active_utility` is persisted in window config and overwritten from `view_state.active_utility_id` on render, so there are two sources of truth. The active tool is app session state (`active_tool_id`).
4. Neither Blueprint nor Preview has a camera utility (pan or zoom) for its own window.
5. Blueprint chrome (guides, margins, inherited-frame strokes) cannot be toggled. These must be window options.
6. `addPage` and `canvasDrop` write the invoking window's `activePageId` as a side effect of an app command.
7. `focusPreflightIssue` is an app command that claims to scroll and highlight, but it only selects. It must also frame the issue in Blueprint windows.
8. `setActivePage` and `setCamera` handlers emit nothing. Window actions must write their own window's config.
9. Exports and `deleteSelection` carry inconsistent `action_destructive` flags. A download is not destructive.
10. The inspection panel mixes form fields with an embedded artboard drawing, which breaks the one-purpose rule.
11. The window-measure doc is stale, and the TypeScript twin of the window config has drifted from the Rust config.
12. When no Blueprint is addressed, the handler returns silently without feedback.
13. Engagement status shows the raw page id instead of the page name.
14. Preflight runs synchronously in render and in context menus.
15. Inspector edits commit only on blur, with no live preview.
