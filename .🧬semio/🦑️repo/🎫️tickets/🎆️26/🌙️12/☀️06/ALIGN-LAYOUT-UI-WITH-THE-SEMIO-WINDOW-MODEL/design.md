# Layout Window Model Design

## Target classification
| Item | Scope | Kind |
|---|---|---|
| Select (`select`, key V) | app | Tool |
| Transform (`transform`, key T) with move, rotate, scale and uniform-scale handle settings | app | Tool, with tool measures |
| Pan (`pan`, key H, middle drag and wheel) | Blueprint and Preview | Utility |
| Zoom to fit page, zoom to selection | each window | Window actions |
| `setCamera`, `setActivePage` | each window | Window actions that write the addressed window's config |
| Active page, camera | each window | Window options and config |
| Guides, margins, inherited-frame strokes | Blueprint | Window options (toggles) |
| `addPage`, `addFrame`, `patch*`, `deleteSelection`, `clearPageDrawing` (destructive, explicit page id), transform verbs, exports | app | Commands |
| `canvasDrop`, `canvasDragOver`, `canvasDragLeave` | Blueprint | Window actions: they read and write the addressed Blueprint window (its page, camera and drop-preview transient) |
| `focusPreflightIssue` | app | Command: selects the issue and frames it in every Blueprint window |

## Windows (one purpose each)
- Blueprint: clean authoring canvas. Chrome visibility is controlled by window options only. Its config (`LayoutWindowConfig`) and transient (`LayoutWindowTransient`) belong to it alone.
- Preview: clean read-only canvas with its own read model (`LayoutPreviewWindowConfig`, no transient). Shared canvas helpers take only the inputs they read (page id, camera, `CanvasChrome`), never one window kind's config record; the neutral `windows/config-record` module holds only what both configs share (default page id, framing request, the config macro).
- Document tree, Catalogue, Preflight list, Inspector form: one purpose each. The Inspector loses its embedded artboard drawing and runs no render work: a page Drawing is a child artifact whose artboard is edited in its own Drawing source (mirroring its size into the document would drift), so the Inspector offers no artboard size fields and clears a page Drawing through the destructive `clearPageDrawing` command.

## Rules applied
- The active tool is app session state (`active_tool_id`) and never window config. `active_utility` is removed from `LayoutWindowConfig`.
- Commands never write window config as a hidden side effect, except a declared multi-window effect such as focusing a preflight issue.
- Declared exception: the translate, rotate and scale gestures write the transform-tool gesture transient of the one addressed window (the open transaction of that window's gesture). Everything else a command emits is document or app config.
- Exports are not destructive. `deleteSelection` is a destructive command.

## Work packages
- A: tools (`select` and `transform` become app tools; remove `active_utility`; the canvas reads `active_tool_id`; tool measures; fixtures).
- B: window utilities, options and actions (Pan utility, chrome toggles, zoom actions, `setCamera` and `setActivePage` write config, separate Blueprint and Preview owners, window measures).
- C: panels and commands (single-purpose Inspector, `focusPreflightIssue` frames the issue, destructive flags, localized engagement label, faults instead of silent no-ops, stale docs and TypeScript twin).
- D: verification (cargo tests, fixtures, browser playground end to end).
