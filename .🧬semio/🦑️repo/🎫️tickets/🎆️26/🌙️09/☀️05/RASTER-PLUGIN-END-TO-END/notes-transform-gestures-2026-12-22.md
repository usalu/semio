# Move, free transform and crop gestures (both hosts)

## Tool ids and keys

| tool | id | proposed key | label EN / DE |
| --- | --- | --- | --- |
| Move | `transformMove` | `q` (verify free) | Move / Verschieben |
| Free Transform | `transformFree` | `shift+t` (`t` is the text tool) | Free Transform / Frei transformieren |
| Crop | `transformCrop` | `c` (verify free) | Crop / Zuschneiden |

## Commands dispatched (each also gets `surfaceId`)

`transformLayer{layerId,controls}` (controls in parent space), `transformSelection{layerId,target,controls,filter}` (controls in target image pixels, `nearest` for a move, `bicubic` for a free transform), `nudgeLayer{dx,dy}` (parent units, selected layers), `cropCanvas{x,y,width,height}` (whole canvas pixels). These are assumptions until the command side confirms them.

## Changed

- `surface/paint/transform-gesture/` new: gesture math, Rust and TypeScript twins, TS test.
- `surface/paint/tests/`: shared fixture `fixtures/transform-gesture`, Rust test `unit/transform-gesture`.
- `surface/paint/transform-tool/` new: wgpu/wasm host state, preview, pointer, keyboard, `TransformEdit`. Drags snap through `RasterHost::snapper`.
- `surface/paint`: `lib`, `raster-host`, `keyboard`, `host-retirement`, `Cargo.toml` (new dependency `semio-framework-pixels-resample`).
- wgpu renderer: `EngineCanvas/paint2d`, `engine-surface-attach/paint-editor-and-composite`, `Interpreter/scene-interaction`.
- React: `Paint2dHost/editing/transform/` new (subjects and overlay), `Paint2dHost` mounts it and hides previewed layers.

## Open

- Not applied: `Shell/targets/wgpu/staging/pointer/keyboard-and-palette/keyboard` is claimed by `raster-s4a`. In the `match &action` that builds `(key, space)` for retained paint2d keys add `semio_ui_wgpu_input::KeyAction::Tab => ("Tab", false),` and `semio_ui_wgpu_input::KeyAction::Escape => ("Escape", false),`. Until then Tab cycling and Escape cancel do not reach the wgpu host.
- Tool registration (`modes/edit` `RASTER_TOOLS`, tool definitions in `app-assembly`) and the four commands.
- React `snap` is passed in by the view-aids work (`useViewSnap`).

## Checked (2026-12-23)

- `bun test`: `transform-gesture/tests` 8 pass, 231 expects; `Paint2dHost/editing/transform/tests` 4 pass, 13 expects; `Paint2dHost/editing/tests` 106 pass.
- `tsc` over `Paint2dHost`: no error in the new or changed files (one existing error in `images`). The `Paint2dHost/tests` DOM tests were not run.
- Rust: `rustfmt` parses the changed files; nothing compiled or run. `Cargo.lock` not updated.
- Neither host was run or looked at in a browser or app.

## Limits

- A mask selection previews its outline only.
- The preview ignores opacity and blend mode and draws above all layers.

## Follow-up 2026-12-23

- Crop starts from `document.canvas` (both hosts).
- `RasterHost::append_canvas_frame` (in `view-aids`) dims outside the canvas and draws its boundary; React shows it too because it renders through the same wasm host. React's preview overlay dims its own pieces outside the canvas.
- A selected-pixels preview swaps the layer's image for one without the lifted pixels (`transform:remainder`): wgpu in `transform-tool`, React through `useTransformPreview`.
- New `surround` in the gesture math (fixture key `surrounds`); new React test and fixture in `Paint2dHost/editing/transform/tests`.
