# 👁️ e1: what the 2D preview shows (gaps 1, 2, 6)

Patch `e1-preview-shown.patch`, stack E, before e2 and e3. Not applied to the live tree. No new crate; one new dependency edge (`semio-s-artifact-procedural-2d-editor-dispatch` -> `semio-os-flow-preview`, for the framer in the instance owner).

## What changed
- Painted set (both editor previews and the viewer): drawings wired into `output-preview` / `output-export`, in wire and list order; with no wire into an output, the terminal drawing nodes in widget order; then the nodes switched on. A node whose document `preview` flag is off stays hidden unless switched on.
- `setPreviewOff { ids?, value? }`: command name, arguments, `previewOff` config row, mutation `SetPreviewOff { ids }`, action and argument labels, menu and mutation-facing texts as in generation3d 420 (descriptions say 2D instead of 3D).
- Difference from 420: a second config row `previewOn` with `SetPreviewOn { ids }`, because an unwired or intermediate node can only be switched on if that choice is stored. `value: false` removes from `previewOff` and adds to `previewOn`.
- The graph's `previewOffJson` is the choices plus every drawing node the preview does not paint, so P on a dimmed source switches it on.
- Shapes with neither fill nor stroke get a 1 px screen-space outline in the theme foreground ink, in previews only. Export paths are not touched.
- Framing: once when the first whole drawing appears, and after `setActiveExample` / `importDrawing` once the drawing differs from the previous one. The viewer sends revision 1 whenever it has a drawing (first appearance only).
- `GENERATION2D_CONFIG_TEXT_MAXIMUM_BYTES` 128 -> 2048, so the two rosters fit. A roster beyond that is refused.

## Limits
- Viewer has no graph window, so it has no `setPreviewOff`; it follows the wiring and the document flag.
- The context menu has no evaluation at hand and labels hide/show from the wiring alone: a source that only feeds a measurement is labelled "Show preview" although it is painted.
- Re-picking the same example does not reframe.
- No per-mutation leaf directories for the two new 2D config mutations (same as the existing `set-show-mode`).
- The hub component descriptor is generated and was not edited.

## Verification
- `stack-tree.py tree <dir> 2d:e1-preview-shown`: e1 applies. At the last check (after a pause) other entries of the stack rejected on their own (`2d:18-dxf-import`, `b4`, `b5`, `b6`, `3d:203`, `420`, `426`, `440`, `442`); e1 was built on a base where the 2d ones applied, so re-check once they are repaired.
- Rust: nothing compiled or run.
- TypeScript: **not run**. The run waited in the `one-local-run.py` queue until it was stopped. To run after applying: `👁️shown-drawings.test.ts`, `🖼️framed-outline.test.ts` (both under the drawing preview's `🧪️tests/🔬️unit`) and `🙈️set-preview-off/🧪️tests/🔮️oracle/🟦️.test.ts`.
- No rendered or browser check.
