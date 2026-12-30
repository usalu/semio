# 📓 Audit: wgpu implementation of the `InkCanvas` surface

Read-only audit. No source edits, no builds, no git commands.

Abbreviations used below (repo-relative):

- `E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`
- `SW` = `E/🎞️Scenes/🎯️targets/🧊️wgpu` (the wgpu ink implementation, crate `semio_renderer_wgpu_scene_ink`)
- `IW` = `E/🗣️Interpreter/🎯️targets/🧊️wgpu` (interpreter glue: focus, pointer routing)
- `RH` = `E/🖋️InkCanvasHost` (React host)
- `UW` = `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu`

## 1. Where the wgpu implementation lives

- `UW` contains no ink code. The only ink references are `ink_canvas: None` test/fixture fields at `UW/⚙️engine/🪟️surfaces/🚚️resource/🧪️tests/🦀️.rs:195` and `SW/🖼️icon-render/📐️request/🦀️.rs:357`. The ticket name suggests the framework target; it is not the implementation.
- The implementation is `SW/✒️ink-canvas-model-state/` (model, gestures, edits) and `SW/🖋️ink-canvas-render/🦀️.rs` (painting). Scene-level dispatch is `SW/🎨️scene-render-entry/🦀️.rs:247` (`SurfaceKind::InkCanvas => render_ink_canvas_step`) and `:490-500` (`render_ink_canvas_step`, reserves `INK_CANVAS_RESERVE_ITEMS` retained items, then calls `render_ink_canvas`).
- Interpreter glue: `IW/🖱️scene-interaction/🦀️.rs:320-360` (routes pointer/scroll events to `InkInteractionJob` and `ink_wheel_into`/`ink_pointer_leave_into`), `IW/🖋️ink-and-vfs-focus/🦀️.rs:78-172` (focused ink editor and key/blur routing).
- Scene schema: `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🖋️ink-canvas-scene/🦀️.rs:45-60` (`SCHEMA = "ink-canvas@1"`; fields `documentJson`, `selectionJson`, `hoveredId`, `activeUtility`, `viewMode`, `interactive`, `interactionDomain`).

## 2. What it paints per block kind

Entry: `render_ink_canvas` at `SW/🖋️ink-canvas-render/🦀️.rs:299-351`. Order: canvas clear (314), scissor (315), grid (317-319, skipped in navigator), each flattened block (324-333, invisible or hidden-edit blocks skipped), selection chrome (335-340), marquee (342-345), inline editor overlay (350).

`draw_ink_item` (148-207) paints:

| kind | wgpu paint | evidence |
|---|---|---|
| stroke | one `push_line` per point pair, width = `strokeWidth * zoom`, min 1px, no joins or caps; no bounding card | 156-174 |
| (all non-stroke) | rounded background card, `background` at alpha 0.9, radius min(6) | 176-177 |
| text | `ink_text_plain` (runs joined, paragraphs by `\n`), one `fontSize*zoom` size, wrapped | 180-184, 67-75 |
| math | raw `tex` string drawn as body-size text. No TeX rendering | 185-188 |
| table | header row from `columns`, cell text from `rows[].cells[].content`, grid lines | 189, 100-129 |
| image | `doc.assets[imageKey]` as data URL, uploaded through `queue_canvas_image_upload`, drawn with `push_raster_quad` stretched to the bounds. Falls back to drawing the key as text | 190, 131-144 |
| group | label `Group · N children`. Children are flattened and drawn separately (`flatten_ink_items`, 25-39) | 191-194 |
| unknown | nothing beyond the card and outline (`_ => {}`) | 195 |

All non-stroke items get an outline: accent when selected, accent at 60% when hovered, panel border otherwise (198-206). Rotation is never applied: `rotation` is read only in `create_ink_item` defaults (`SW/✒️ink-canvas-model-state/🧾️ink-document-model-and-edit-helpers/🦀️.rs:224-258`).

## 3. Gestures and edits

Event model: pointer events become `InkInteractionEvent` (`🔁️ink-interaction-job-scan/🦀️.rs:8-12`: PointerDown/Up/Move). They run in a chunked `InkInteractionJob` (`new` at 102, `step` at 160, one block per step in `scan_one` at 186). Output is written as `inkApplyEvents` actions with `operation` values `addBlock`, `updateBlock`, `removeBlock`, `putAsset`, `setCamera`, and `stream` / `replace` phases. The Rust side only emits events. The document is changed by the note plugin (`🗒️note` ink-apply-events, see section 6).

Per utility, from `🏁️ink-interaction-job-publish-and-close/🦀️.rs`:

- Pan: `utility == "pan"` or middle button, `publish_down` 9-14. Move updates `state.ink_camera` (`publish_move` ~108-120).
- Eraser `eraserStroke` / `eraserPoint`: 21-34; erase events are streamed, handled by `scan_eraser` (job-scan 221).
- Marquee `selectMarquee`: 36-43; points stored in `ink_marquee_points`.
- `selectDirect` double-click: opens the text or table cell editor (`ink_double_click_edit`, 45-49). Single click: hit-test, selection (`write_ink_interaction_selection`, replace or additive with shift), then move (`InkMove`, 50-80).
- Resize: 8 handles (`INK_RESIZE_HANDLES`, publish-close 241); `InkResize` drag is handled in `publish_move` (129-135) and `scan_drag_event` (job-scan 286+).
- Create: `pencil` (stream, creates a stroke), `text`, `image`, `table`, `math` (83-105). `group` cannot be created from the utility set.
- Snap-to-grid on create and move: `ink_maybe_snap_fields` (doc-model 207), `ink_move_gesture` (job-scan 280).
- Stroke erase: `erase_ink_stroke_points_in_item` (doc-model 378) for `eraserPoint`, whole-stroke hit for `eraserStroke`.
- Inline editor (text and table cells only): `ink_edit_for_point` (doc-model 426-440). Keys in `ink_edit_key_into` (event-pages 371+): Enter (newline, or commit in table), Tab (commit, next cell), Escape (cancel), Backspace/Delete (edit draft). Paste into the editor: `ink_edit_paste_into` (clipboard 184).
- Wheel: `ink_wheel_into` (clipboard 306), zoom at cursor.
- Clipboard: copy text (clipboard 27), paste text or image (clipboard 125; image becomes an `image` block with a new asset, 98-124). Copy uses `ink_clipboard_copy_text`.
- Context menu: `ink_canvas_context_menu_target` (`SW/🎨️scene-render-entry/🦀️.rs:152`).
- Hover: `write_ink_interaction_hover` (event-pages 271), `ink_pointer_leave_into` (300).
- Not found in wgpu: math editing (`ink_edit_for_point` returns None for math), group creation, keyboard delete of selected blocks (the Delete key only edits the inline editor, event-pages 392-400), rotation, a `scene`-level undo. Where block removal is triggered by the React host was not verified.

## 4. Where it differs from the React host

Per-kind render differences (React: `RH/🧱️ink-block-views/🟦️.tsx`, `InkItemView` at 70):

- Math: React renders HTML through `inkMathRenderer.render(tex, displayMode)` (109-117, renderer set via `setInkMathRenderer`, line 21). wgpu shows raw TeX text.
- Text: React keeps runs, `fontWeight`, `align`, `whitespace-pre-wrap` and wraps in DOM (56-68). wgpu drops run formatting and alignment.
- Image: React uses `object-contain` (147-155), keeps aspect ratio. wgpu stretches the full texture to the rect.
- Stroke: React draws an SVG path with round caps and joins (156-165). wgpu draws separate line segments with no joins.
- Table: React draws a semantic `<table>` with a header row (119-146). wgpu draws text cells and grid lines, with no wrapping or clipping.
- Rotation: React applies CSS `rotate(...)` (~line 95-100). wgpu ignores it.
- Unknown kind: React returns `null` (`InkItemView` line 175), so nothing is drawn. wgpu draws the card and outline.
- Hidden: both skip invisible blocks (React 86, wgpu 326).
- Group label, grid, selection handles and flatten order match (React `flattenInkItems` in `RH/📐️ink-geometry/🟦️.ts:66-73` is the same as wgpu 25-39).
- Gesture logic is described as a port: the wgpu doc comments say they "mirror" React handlers (`SW/🖋️ink-canvas-render/🦀️.rs:7-13`). Parity was not verified line by line.
- Interaction limits that React does not have: wgpu refuses gestures when the document is over 16 KiB (`INK_INTERACTION_DOCUMENT_BYTE_CAPACITY`, `SW/✒️ink-canvas-model-state/🔎️ink-interaction-document-and-block-scanning/🦀️.rs:7`), has more than 256 blocks or assets (`INK_INTERACTION_ITEM_CAPACITY`, same file:9, checked in `checked_ink_document`, clipboard file 215-254 returns `ItemCredits`/`ByteCredits`). Rendering has no such cap (`render_ink_canvas` reads the whole document). So a document can paint but be uneditable. React has no equivalent limit (not verified).

## 5. How it parses the document

- Scene payload: `documentJson` is a JSON string inside the scene (`ink-canvas-scene/🦀️.rs:45-60`).
- Render (`render_ink_canvas` 304): `serde_json::from_str::<InkDocumentJson>(...).unwrap_or_default()`. On any parse error the canvas silently renders empty. The `schema` field is not checked (the default is `ink.document`, doc-model ~line 50-80).
- `InkDocumentJson` (`doc-model/🦀️.rs:49-82`) is `#[serde(rename_all = "camelCase", default)]`. Blocks are `Vec<Value>`, so there is no typed block schema. Any kind is accepted. Assets are `HashMap<String, Value>`.
- Interaction (`checked_ink_document`, clipboard 215-254): size caps, then `validate_ink_value` (depth and node budget, clipboard 256+), then a hand-written byte scanner (`collect_ink_document_block_positions`, scanning file 74-227) that records block source spans so edits can be emitted without re-serialising the whole document. Parse failure here returns `Structure`.
- Panics: `publish_move` uses `expect("validated retained ink block")` (`🏁️ink-interaction-job-publish-and-close/🦀️.rs:146`) and `scene-interaction` uses `expect("ink job retained")` (`IW/🖱️scene-interaction/🦀️.rs:355`). These are invariants, not validated at the boundary.
- React parse: `parseInkScene` (`RH/🧾️ink-model/🟦️.ts:133-141`) requires `schema === "ink.document"` and an array `blocks`, otherwise returns `null`, and the host shows `emptySceneLabel` (`RH/🟦️.tsx:45`). Selection is parsed by `parseSelectionIds` (144-150). wgpu does not check the schema.

## 6. Unknown block kind

- Parse: accepted (`blocks: Vec<Value>`), no error.
- Paint (wgpu): background card and outline only (`_ => {}`, render 195). The block is still selectable (`scan_hit` uses generic bounds, job-scan 366-390).
- Paint (React): `null` (block-views 175). Not selectable by visuals, geometry still generic (`RH/📐️ink-geometry`, not verified).
- Edit: `ink_item_bounds` works for any kind (doc-model 106-131, only strokes special-cased). Move, resize and delete work.
- Write path: the note plugin's `ink-apply-events` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/...` under `🗒️note`, not read in depth) decides validity. Not verified.

## 7. Plug points for a new `widget` block kind (declarative preview)

Primitives requested: rect, ellipse, path, text, image, plus hit regions. Current draw API (`UW/🖍️draw/🏷️types/🖊️draw-list-queries-and-push/🦀️.rs`): `push_solid` 226, `push_rounded` 288, `push_raster_quad` 404, `push_line` 433, `push_dashed_line` 524, `push_triangle_fan` 475. There is no ellipse or path primitive. Ellipse must be tessellated to a fan (filled, convex only) or lines (outline). Filled non-convex paths are not supported. Text uses the `draw_text` / `draw_text_wrapped` helpers imported via `super::*` (defined elsewhere, not located).

Plug points, in order:

1. Document model (shared): add `"widget"` to the block kind set. There is no kind enum on the Rust side (blocks are `Value`). TS: the `InkItem` union in `RH/🧾️ink-model/🟦️.ts` and the creation defaults `RH/🌳️ink-document-ops/🟦️.ts:124-138`. Rust creation: `create_ink_item` (`SW/✒️.../🧾️ink-document-model-and-edit-helpers/🦀️.rs:224-258`). The JSON schema for `ink.document` was not located.
2. wgpu paint: `draw_ink_item` match (`SW/🖋️ink-canvas-render/🦀️.rs:179-196`), add `"widget" => draw_ink_widget(...)`. Map `primitives[]`: rect to `push_solid`/`push_rounded`, ellipse to tessellated `push_triangle_fan` or `push_line`, path to `push_line` segments, text to `draw_text`, image to `push_raster_quad` (resolve asset as in `draw_ink_image` 131-144). The per-kind card at 176-177 should be skipped for widgets.
3. wgpu retained budget: `render_ink_canvas_step` reserves `INK_CANVAS_RESERVE_ITEMS` (`SW/🎨️scene-render-entry/🦀️.rs:491`). Widget primitives must be counted in that reserve or `try_reserve_retained_items` faults.
4. wgpu hit regions: block-level hit uses bounds only (`scan_hit`, job-scan 366-390). Sub-regions need (a) `ctx.input.register_hit(HitTarget { ... })` as in `render_ink_edit` (render 225), and (b) interaction ids: `ink_interaction_id` (event-pages 245) and `write_ink_interaction_hover` / `write_ink_interaction_selection` (event-pages 249-290). Event routing for them goes in `IW/🖱️scene-interaction/🦀️.rs:320-360`.
5. wgpu limits: `checked_ink_document` (clipboard 215-254) and the 16 KiB / 256 caps (`🔎️ink-interaction-document-and-block-scanning/🦀️.rs:7-9`). A preview with many primitives inflates `documentJson` and will push the document over the cap, which silently disables editing. Either store the preview outside the block (asset) or raise the cap deliberately.
6. React paint: add a `widget` branch in `InkItemView` (`RH/🧱️ink-block-views/🟦️.tsx`), before the fallthrough `return null` (175). Render the same primitives as SVG.
7. Shared contract: no shared declarative preview schema exists. Define it once (schema-first) and have both targets consume it. The current wgpu and React code would both need a primitive list parser.
8. Tests to extend: `SW/🧪️tests/🔬️wgpu-ink-canvas/🦀️.rs` (sample_block, hit, resize, clipboard, card-token tests), `UW/🧪️tests/🧫️fixtures/🖋️ink-canvas-editing/🔣️.json` (shared fixture), and the React story `RH/📖️stories/🧪️.story.tsx`.

## 8. Which renderer ships by default, and where that is decided

Decided in code, not per product config:

- Build default: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts:42`: `const renderer = process.env.SEMIO_RENDERER ?? "react";`. It is forwarded as `import.meta.env.VITE_SEMIO_RENDERER` (line 255). The vite plugin set changes on `renderer === "wgpu"` (line 209, 244).
- Dev runner: `🧑‍💻dev/🟦️.ts:17`: `VITE_SEMIO_RENDERER ?? SEMIO_RENDERER ?? "react"`.
- Invocation table: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🟦️.ts:71-74` forces `react` for demonstrator targets. Line 76-77 forces `wgpu` for `framework-os-dev:<app>-native-<mode>`. Line 78 derives the renderer from the target name `prepare|activate|serve|dev|build-<app>-(react|wgpu)-<mode>`.
- Web wgpu server: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/📜️script.ts:53` sets `SEMIO_RENDERER = "wgpu"`. Native entry: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/🟦️.ts` (not read in depth).
- Release artifacts: web release targets are named `build-{variant}-react-release` (`🦑️repo/.../🏗️build/📸️snapshot/🎯️source/🧬️generated/🔣️.json:73`) and `prepare-*-react-release` (`♻️mit-bestand/🧺️demonstrator/📋️project.json:87-89`).
- Per document: the renderer is set per open target by the trusted bundle (`🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🏗️loader/🦀️.rs:317-319`), and admitted by `🧰️framework/🔨️modules/📇️directory/🧬️schema/🌐️browser-actor/🟦️.ts:70` (react or wgpu). The Rust admission for a missing renderer is `🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🌐️browser-actor/🦀️.rs:117` (`None => matches!(renderer, "react" | "wgpu")`). Not verified which renderer applies to `ink.document` in shipped bundles.

What the shipped desktop and web products actually run: NOT VERIFIED. The web release artifacts are built with react. The desktop native target is wgpu (`native-` targets), but whether the packaged desktop release uses it was not read.

## 9. Not verified

- Which renderer `ink.document` open targets declare in shipped catalog bundles.
- Shipped desktop packaging (which target is released).
- Where the React host removes blocks (delete path) and whether React hit-tests unknown kinds.
- Where `draw_text` and `draw_text_wrapped` are defined.
- The `ink.document` JSON schema location and the note plugin's validation of `inkApplyEvents`.
- `setInkMathRenderer` default implementation in React.

The audit's later missing pending-raster test path was an obsolete declaration. The row identity fixtures already run through the row module, and the raster frame cost suite is included by the scene-ink test crate. The dangling include was removed and the scoped diff check passed in `20261227T003845683Z-43492-msmphm`. The larger wgpu reactor and scene suites still require native verification.
