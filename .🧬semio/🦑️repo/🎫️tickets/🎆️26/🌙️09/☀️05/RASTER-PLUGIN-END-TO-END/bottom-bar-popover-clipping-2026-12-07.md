# Bottom bar Tool strip: clipping and dismissal

## Root cause
1. Clipping: `Panel` (chrome-hosted, anchor bottom-middle) renders a `WindowChrome` whose stack is `overflow-clip` and only as tall as the (empty) body, 24 px. The cap row is `absolute bottom-0` and its upward-growing `Ribbon` rows lie outside that box, so they were clipped (invisible and not hit-testable, so clicks fell through to the paint canvas overlay). An existing test in shell-components-1 already stated that a chrome-hosted stack must be `overflow-visible`, but Panel never applied it.
2. Dismissal: nothing closed a visible chrome-hosted panel on Escape or outside press. A real Escape was also `preventDefault`ed by another shell handler before it reached document bubble listeners, so the listener must run in capture phase.
3. Window "Actions" pane (Composite): intentional pinning. It is a `Pane` with its own fold toggle and exclusive-pane state in `Window`, not a popover; left unchanged (not a shell bug).

## Files changed
- elements/🖼️Panel/🟦️.tsx: stack gets `overflow-visible` when chrome-hosted; new `transient` prop folds the panel via `onVisibleChange(false)` on Escape (capture, ignores editable/dialog/menu/listbox targets) and on outside pointerdown.
- ShellHost/🖼️canvas-footer/🟠️footer-items/🟦️.ts x: `transient: anchor === "bottom-middle"` (Tool/Command strips). Side panels (Settings, Details) stay pinned.
- elements/🖼️Panel/🧪️tests/🧩️component/🟦️.tsx: new "strip-only chrome-hosted panel" tests (not clipped; folds on Escape and outside press; no fold on inside press; pinned unless transient).

## Tests
Panel component test file: 4/4 pass (repo test-file). shell-components-1 has no runner rule so it could not be run by test-file.

## Live verification (127.0.0.1:56545, 1024x768)
- Tool chip opens strip; elementFromPoint at Select Layers and Marquee Select returns the tab; screenshot shows the strip. Brush: hit-test returned the tab after scrolling it into the 300 px strip.
- Escape closes it (real key); outside pointerdown closes it (synthetic on body, real outside click was not permitted).
- Note: Panel edits caused a full Vite reload, so the tab is back on the default example ("Demo"), not "Emblem Study".
