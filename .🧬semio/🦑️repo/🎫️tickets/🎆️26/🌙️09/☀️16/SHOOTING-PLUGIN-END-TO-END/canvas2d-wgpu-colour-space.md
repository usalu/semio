# Canvas2d WGPU: document colours against the web canvas

## Findings (2026-12-23)

1. `canvas_color_channels` (`🖌️canvas2d/🪣️packet-image-and-blend`) puts document sRGB channels unchanged into the linear `Rgba`. The surface view is sRGB, so they are encoded a second time: 200/100/50 paints as 229/168/124.
2. Gradients mix through `canvas_mix_rgba` on those values. After fix 1 the stops must still mix in sRGB (mix the channels, then convert once).
3. Blend modes of layers and groups go through `🫥️scopes`, which composite in premultiplied sRGB and are correct. The per-fill `canvas_apply_blend_mode` receives `None` at every production call site (`render_canvas_scene_node`, `render_canvas_shape_fill`); only tests exercise it.
4. Translucent paint inside one layer is blended by fixed-function alpha blending on an sRGB target, so in linear space. A web canvas blends in sRGB: half-transparent black over white is 128 there and 188 here. This is true of all UI pipelines, not only of Canvas2d, and no colour conversion at the draw boundary removes it.

## Size

- Fixes 1 and 2: one shared conversion in `canvas_color_channels` / `canvas_gradient_color_at`, callers unchanged (theme colours are already linear and do not pass through it), plus a fixture for opaque solid and two-stop gradient. About half an hour.
- Fix 4: the 2D canvas content has to be painted with sRGB-space blending (a non-sRGB view holding encoded values, with a second set of UI/vector/raster pipelines, or one scope per translucent paint, which costs a pass each). Renderer-wide work, well over an hour.
