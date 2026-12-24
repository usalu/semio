# Canvas2d colour space: WGPU against the web canvas and SVG/PNG

## Result
| Finding | State |
| --- | --- |
| 1 opaque document colours were shown lighter (200/100/50 as 229/168/124) | fixed (`canvas_document_color`, `canvas_color_channels`) |
| 2 gradients mixed in linear light | fixed (`canvas_gradient_color_at` mixes in sRGB, converts once) |
| 3 layer/group blend modes | were already correct (scopes); per-fill blend is `None` in production |
| 4 translucent paint blended in linear light (half black over white 188, web 128) | fixed with a paint space per draw layer |

## Fix 4
- `DrawList::begin_srgb_paint` / `end_srgb_paint`; `DrawLayer.space: PaintSpace` (`Linear` default, `Srgb`).
- sRGB layers are painted through the non-sRGB view of the same target by pipelines whose shader entry `fs_srgb` writes encoded values. No extra texture and no extra pass.
- Sized scopes opened in sRGB paint keep premultiplied sRGB texels and are composited by `fs_composite_srgb`.
- Opened by `render_canvas_2d` and around the finished SVG preview raster in `render_icon_render`. Interface chrome is unchanged.
- Limits: a raster quad is still filtered in linear light; 2D surfaces that do not go through `render_canvas_2d` keep linear blending; an unsized `begin_group_alpha` group still composites in linear light.

## Shooting PNG export and preview
- Both take the request of `shooting_icon_render_request_json` (`editor/commands/export`, `editor/modes/edit/windows/icon`) and both run `IconSvgExport`, so camera and fit are the same.
- PNG composites background, surfaces and vectors in sRGB, as an SVG viewer does. With default shaded fill the surfaces come from the GPU world pass, the preview's from the SVG fills: pixel equality of those surfaces is not proven.
- The `photos:out` media port is a third path (`shooting_scene_svg` then `rasterize_svg_to_png_base64`).

## Checks
- `repo ... capacity run --memory=300 -- repo ... cargo --store=shared --configuration=prototype -- test -p semio-ui-wgpu-render --lib paint_space`: 2 passed, including a GPU readback on this Mac (fixture `draw/tests/paint-space`, quads and vector triangles, with and without a scope).
- `bun test draw/tests/🟦️.ts -t "paint spaces"` (`@napi-rs/canvas` and three.js confirm the fixture values): 1 pass, 24 expects.
- Fleet `test-file Canvas2dHost/tests/colour-space/🟦️.ts` (`@napi-rs/canvas`, fixes 1 and 2): 4 pass.
- Not run: the Rust test `document_colours_show_as_on_the_web_canvas` (`semio-renderer-wgpu-scene-ink-tests`); the other `semio-ui-wgpu-render` lib tests; the `semio-ui-draw-contract` tests. Fleet `cargo check .` found no worker with 6144 MB.
- Not compiled: `semio-renderer-wgpu-scene-canvas2d` and `semio-renderer-wgpu-icon-host` with the `begin_srgb_paint` calls (stopped to leave memory to the Shooting build).
- The three calls in `canvas2d/shape-fills-and-render` were overwritten once by another writer (Dec 23, 23:11) and applied again; check they are still there before the wider run: `grep -n srgb_paint` must show three lines.
