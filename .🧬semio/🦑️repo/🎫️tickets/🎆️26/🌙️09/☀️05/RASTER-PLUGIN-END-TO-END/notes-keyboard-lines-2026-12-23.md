# Straight lines, Shift+Enter and Shift+click, 2026-12-23

Patch: `keyboard-lines.patch`. **Requires the second wave.** Order: live + `second-wave-mount-live.patch` (22:31) + `keyboard-react-selection.patch` + `keyboard-wgpu.patch` (22:13) + this. No Rust was compiled or run; no typecheck or browser run.

## Fitted to the second wave
- `push` takes a pressure. A Shift+click passes the pointer's (`pointer_pressure`: the pen's, else full). A key press first clears it, so a keyboard line never carries a pen's old pressure.
- React: the line's start is a copy of the stored end, so it takes this click's pen pressure, not the last stroke's.
- `keyboard-react-selection.patch` was updated too: the second wave's guide-capacity test rendered the view section from Inspection; it now renders the Image tab. So that patch also requires the second wave.
- Read for other breaks (new fields and literals, signatures, match arms): none found. The second wave's `LISTED_GUIDES` 11 settles the 33-row view section.
- Fixed here: since the Shift+click round this patch added `hover_stroke` and `remember_stroke_end` twice each in `🖥️raster-host` (harmless, from my patch build).
- Seen in the second wave, not changed: React gives a pen's release sample pressure 1.0, native repeats the last sample's.

## Behaviour (both hosts)
Shift+Enter (pixel cursor) and Shift+click (mouse, pen) paint a straight line from the END of the last stroke of the same tool on the same layer to the target: one ordinary stroke, one undo step, lines chain. Brush, pencil, eraser, clone, heal, smudge, dodge, burn.
- One memory for both: per layer, tool, paint target (pixels or mask) and size, written by mouse, pen and keyboard strokes. It survives tool switches, lives with the canvas and is not persisted. A cancelled stroke or one on a locked layer is not written; a stroke the program later refuses, or one since undone, still counts.
- No earlier stroke: a single dab, or an ordinary stroke for a click. Cursor on the end: a single dab. Key repeat: ignored.
- While Shift is held over the canvas with the pointer, the line is previewed.
- Selection tools keep Shift as "add to selection" (keys and pointer).
- A line is never refused for its length. It is sent as its two ends; only a retouch line past what one edit carries is painted up to that point (below).
- React sends `paintStroke` / `retouchStroke` with the pointer stroke's held preview. Native runs the pointer stroke's own gesture.

## Shift+drag
No straight horizontal or vertical drag constraint exists for painting in either host (Shift constrains only the move, free-transform and crop tools), so none was added and no click/drag threshold is needed. A Shift press paints the line to the pressed pixel, and dragging on continues the same stroke freehand, one undo. Before, Shift+drag with a paint tool was a plain freehand stroke.

## Limits on a two-point line (read, not run beyond the tests)
Neither host samples the line: both send the two ends and the kernel places the dabs.

| Stage | Brush, pencil, eraser | Clone, heal, smudge, dodge, burn |
| --- | --- | --- |
| Host | 2,048 points per dispatch | 8,192 points, path bytes, 65,536 dabs |
| Action bridge, command | 1 to 2,048 points | size clamped to 1 to 1,024 px |
| Mutation invariant | 131,072 points, ±262,144 px | 8,192 points, ±32,768 px, 65,536 dabs |
| Kernel | image up to 67,108,864 px; paints the stroke's bounding box | dab walk, 65,536 |
| Job budgets | sized by image and bytes, not by length | two points are far inside them |

Only the retouch dab cap and coordinate range depend on length. A line inside an image (side at most 16,384 px) is at most 23,171 px, so they are reached only with an end far outside it. Both hosts then end the line at the farthest point that fits (`straightRetouchEnd` / `straight_retouch_end`). The earlier "line too long" refusal and its EN/DE texts are gone. Apply time of a very long retouch line with a large brush was not measured.

## Binding
Shell control `ui.paint.straightLine`, default `shift+enter`, "Paint straight line" / "Gerade Linie malen", listed and remappable in the keybinding settings of both hosts. It is a surface control: no shell verb, not reserved against apps, so it is not in wgpu's `SHELL_SHORTCUT_ROWS` but in the new `SURFACE_SHORTCUT_ROWS`.

## Conflicts
- No shell row uses `shift+enter` (`mod+shift+enter` focuses a window, `alt+enter` accepts a history edit).
- The WFC editors and graph canvases use `shift+enter`; they are other surfaces, and the paint canvas takes it only with a stroke tool.
- The second wave's move-tool Shift+Enter pick is not a stroke tool.
- A remap onto a tool letter wins on the focused canvas and is not flagged in settings (shell rows without a modifier key never are).

## Shift+click conflicts
Selection tools are untouched (guarded by stroke tool; tested in React). Alt+click still sets the clone and heal source, with or without Shift. Bucket, wand, eyedropper, gradient and the transform tools are unchanged. Only the key is remappable; Shift+click is a fixed pointer gesture.

## Differences between hosts that already existed
- Clone and heal source: `S` in React, Alt+Enter native.
- A Shift+arrow anchor draws a retouch segment with every retouch tool natively, with smudge only in React.
- A retouch dab is one point natively, two equal points in React.

## Run
On the stacked tree, patched files overlaid from a scratch folder (deleted):
- `📏️keyboard-lines` 25 of 25, `⌨️raster-keyboard-journey` 2 of 2, `🖱️selection-focus` 87 of 87, `🚚️image-content` 31 of 31, `⌨️paint-keyboard` 12 of 12, image panel `bun test` 3 of 3. The `📏️view-aids` overlay test (`bun:test`) was not run.
- Minimal vitest config with the second wave's React aliases plus its two `PointPlot` exports; `🖋️drawing/🧵️textures/🟦️.ts`, imported by the live tree and absent, was stubbed.
- Fixture: `🎨️paint/🧪️tests/🧫️fixtures/📏️keyboard-lines/🔣️.json`, read by both hosts.
- Native test `🎨️paint/🧪️tests/🔬️unit/📏️keyboard-lines/🦀️.rs`: all patched Rust parses (`rustfmt`); not run.
- The three keyboard patches apply without offset or fuzz. At 22:37 the live `📤️export` files changed under the check (the second wave's export scaling appears to be landing), and two of its hunks there no longer apply; re-check the stack when it has landed.

## Not covered
- Held previews have no test. A line across 8,000 px is tested for brush and smudge on an 8,192 × 16 layer in both hosts (native not run).
- The native shell step that turns the chord in force into `PixelKeyInput.line` has no test.
- Native preview: redraws only on pointer events, so pressing or releasing Shift with a still pointer shows nothing until it moves, and leaving the canvas with Shift held keeps the line until the next event. That a plain hover repaints the native canvas was not verified.
