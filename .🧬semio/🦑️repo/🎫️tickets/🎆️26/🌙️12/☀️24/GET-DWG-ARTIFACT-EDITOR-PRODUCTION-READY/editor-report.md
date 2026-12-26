# 🧾️ Editor lane report

Status: features written, compile not yet verified (see Verification).

## What is written
Root `AC = ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any`.

| Path | Content |
|---|---|
| `AC/✏️editor/🦀️.rs` | `dwg_editor!` macro (both standards), manifest, rendering, context menu, clipboard, topology |
| `AC/✏️editor/🕹️interaction` | pure engine: 36 tools, grips, window and crossing selection, snapping, ortho, polar, typed input, commands |
| `AC/✏️editor/🎮️commands` | command channel, declarations, utilities, keybindings, retained work |
| `AC/✏️editor/📤️export` | PNG (own scanline raster, framework PNG encoder), one-page PDF (own writer), R12 DXF (stdio DXF model and printer) |
| `AC/✏️editor/📌️panels` | layers, properties, sheet tabs, layouts, block library with SVG previews, information, notices with reasons, find, export buttons |
| `AC/✏️editor/🎭️modes` | canvas window: Model and layout tabs above the surface, overlay lane, other users' selections |
| `AC/✏️editor/{🧠️session,🫧️transient,📐️input,🏷️labels,📋️clipboard}` | session, coordinate entry, EN/DE labels, clipboard |
| `AC/👁️viewer` | shared `🖼️canvas`; read-only viewer with picking, layer visibility, sheets, measures, notices, peer selections |
| `4️⃣ac1018/...` | thin wrappers over AC1024; examples built in code and from the real file |

## Fixed in this pass
- Both reviewer compile errors (`for &command`, optional paste position).
- Side windows could not run any command: the session was a canvas window transient, which a panel view cannot address. It is now the app transient that canvas and panels share.
- A release after Escape drew or selected; it now does nothing.
- Viewer and editor topology covered model space only.
- Framing did not change when another document was loaded.
- Paste went to model space; it now goes to the space of the current selection.

## Not done or limited
- Paste with an empty selection lands in model space: the framework gives paste neither view state nor transient. Clean fix: a framework paste hook that receives the window.
- Viewers measure the selection (length, area, size, angle, radius, centre distance, ΔX/ΔY, gap). No point-to-point measuring by clicking: viewers have no command channel.
- DXF export is picture-faithful: blocks, dimensions and hatches become lines and polylines, fills are dropped.
- PNG text uses the 8 × 8 ASCII faces (copied from the UI typography module); other characters show as boxes. PDF text is Courier, Latin-1.
- Export runs in one step without progress or cancel.
- No third-party reader checks PNG, PDF or DXF output, nor measurements and gestures.
- Two canvas windows of one document share one session (camera, tool, gesture).
- Nothing was tried in a running app.

## Verification
- **Not compiled, no test run.** My queued check never reached cargo; the wait loop is stopped. The coordinator's combined check (`scratchpad/run-all.log`) was still empty when this pass ended.
- `rustfmt` parses the changed editor files.
- `🖊️dwg/Cargo.lock` was extended by hand for the new edges `semio-framework-pixels`, `semio-framework-io-base64`, `semio-s-artifact-stdio-dxf-snapshot` (additions only). If `--locked` refuses it, one unlocked run fixes it.
- After a clean `--lib` check, run the tests: `-p semio-s-artifact-stdio-dwg-editor`, `-p …-dwg-editor-ac1018`, `-p …-dwg-examples`.
- Likely places for type errors: `ui::` builder calls, the new app transient (`retained: true`), the export module.

## Tests written
- Engine gestures (`✏️editor/🕹️interaction/🧪️tests`), now also Escape-then-release and the four exports.
- Export (`✏️editor/📤️export/🧪️tests`): PNG decodes, PDF offsets, DXF reads back, dashes, empty drawing.
- Canvas overlay and the 20 000 line performance law, manifest law, panels (now block preview and sheet tabs), viewer painting and measures, teaching plan.
