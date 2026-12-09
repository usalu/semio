# Window Model Audit (Read-Only, 2026-12-06)

Paths relative to `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`.

## Violations
1. App commands read one window's config implicitly for their page: `🎮️commands/➕️add-page`, `🖼️add-frame`, `🩹️patch-frame`, `🧵️patch-page`, `🧭️gumball` (`current(cfg)`). Fix: explicit page id or derive from the frame/selection, as `deleteSelection` does.
2. `canvasDrop` is an app `.command` but reads and writes one Blueprint window (config + transient). Translate/rotate/scale write the addressed window's `transform_tool` gesture transient.
3. `setTransformHandle` is declared as a View `ActionDefinition` (window-specific) but writes app config: must be an app command.
4. Preview reuses the Blueprint read model (`LayoutWindowConfig` via `From`, shared transient type, `layout-play-app` reads Blueprint config for Preview).
5. Preview TS twin types the state as the Blueprint `LayoutWindowConfig`.
6. Inspector still runs drawing-engine render work (`📌️panels/🔍️inspection/🖼️drawing-work`) to obtain the drawing canvas size.
7. Silent no-ops instead of faults: `setActivePage`, `setCamera`, `setWindowOption`, `deleteSelection` (handle path), `focusPreflightIssue` (no target), `canvasDragOver` (non-Blueprint), gumball (unparsed phase).
8. `clearPageDrawing` is a destructive removal through generic `patchPage` without `.destructive()`.
9. Preview is read-only only by UI registration: `requires_blueprint_canvas` covers canvas verbs only; authoring verbs addressed to Preview are accepted.
10. Stale docs/paths: `🎭️modes/✏️edit/🦀️.rs:14`, focus docstring `crate::editor::layout::…`, crate doc naming `🦀️config.rs` etc.
11. Engagement status and context menu read Blueprint config for Preview.

## Compliant
Tools (`select`, `transform`) app-wide via `.tool`; `pan` utility on both window kinds; Blueprint window options in window config; `setActivePage`/`setCamera` write only the addressed window; two single-canvas window kinds; EN/DE labels everywhere; `deleteSelection` destructive; `focusPreflightIssue` frames every Blueprint window; chrome gated by window options.
