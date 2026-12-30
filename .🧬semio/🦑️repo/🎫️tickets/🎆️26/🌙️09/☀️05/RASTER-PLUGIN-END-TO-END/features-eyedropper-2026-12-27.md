# 💧️ Eyedropper: sample all layers and sample size, 2026-12-27

**One patch, `features-eyedropper-2026-12-27.patch` (33 files), live source not edited.** Stacks with `-F0` on `port-rust-core`, `features-a`, `features-c`, `features-d`, `features-b`, `port-ui`. Shadow: `~/raster-features-qm/{base,new}`.

## Behaviour

- Tool options: sample size (point, 3×3, 5×5) and "Sample all layers", English and German. Own session settings, separate from the wand's.
- All layers: both hosts read the `RasterHost` composite that is on screen, at the world position under the pointer, so zoom and pan apply. A fully transparent place keeps the foreground colour; React says so, wgpu stays silent.
- Larger windows are averaged with opacity weighting and clipped to the image. A point sample of the selected layer is unchanged, including transparent pixels.
- Mask target: always the layer mask, averaged over the window.
- Keyboard: the pixel cursor lives on the selected layer, so a keyboard pick still needs one and reaches only its extent. In React, layer sampling also needs that layer visible; sampling all layers does not.

## Ran

- TypeScript window test against its fixture and `sharp`, under a `node` shim (not `bun test`).
- `rustfmt` parse of the changed `.rs`, JSON parse, TypeScript transpile of the changed `.ts`/`.tsx` (syntax, no type check).
- No cargo, no browser.

## To run after landing

- Pixels crate `sample` tests (Rust and `🔲️pixels/💧️sample/🧪️tests/🟦️.ts`).
- Surface paint tests (`eyedropper_samples_the_composite_of_all_layers`, the existing sample tests) and its wasm build.
- UI scene `paint2d_editing_options_preserve_the_neutral_carrier`.
- Raster: `set-paint-tool`, mode tool-option tests, wire and action-bridge laws, config unit test; wgpu paint2d laws; React type check and Paint2dHost tests.
- Browser: pick with all layers on over a second layer, zoomed and panned; 5×5 at an edge; transparent place.
