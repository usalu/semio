# Raster drawing (WGPU and React)

## WGPU
- Every PNG request goes through `IconSvgExport` over a lent view of the one decoded mesh (`World3dMeshAsset::lend`), then the GPU. The lent view is finished and closed before the World pass; the owned asset lives in `World3dState`.
- Surfaces come from the GPU only when fill is on, `fillStyle` is `shaded`, there is no `fillColor` and no layer mapping changes a fill or hides a layer. Otherwise the vector fills are rasterized.
- Anti-aliasing: the same prepared packet is rendered 4 times with rotated-grid sub-pixel offsets and accumulated in linear light. No MSAA, no device-size limit.
- Composite order, in sRGB space as an SVG viewer paints: background, surfaces (alpha × fillOpacity), vector layer, ellipse mask. Output is straight alpha.
- The vector layer is rasterized at 2× and box-filtered, because `tiny-skia` draws strokes up to 1 px wide as hairlines at 1:1 and thins diagonals.
- World shader: the neutral profile (`NeutralFlatLit`, used by icon PNG, icon SVG and unshadowed) is `(ambient + sun·max(n·l,0))·diffuse + emissive`, no tone curve. Shadows apply when `shadowEnabled` (the SVG has none). The live world keeps its look.
- PNG has an `sRGB` chunk. Compression is unchanged (fixed Huffman): dynamic Huffman is not a small change.

## React
`🔌️host-ports/🖼️raster/🟦️.ts`: three.js surfaces (Lambert, flat shading, light × π, pixel ratio 1, MSAA) below the `drawIconSvg` line sections, composited on a 2D canvas. The PNG is encoded by the canvas, so it has no `sRGB` chunk of ours.

## Checks
- `python3 raster-drawing-isolation.py`: 5 passed (Rust plan and compositor).
- `python3 raster-shader-isolation.py`: plain, painted and authored WGSL valid (naga).
- `repo tools exec --light bun -- x vitest run --config raster-vitest.config.ts`: 5 passed, with the installed Chrome standing in for the missing Playwright Chromium.
- `tsc` with `raster-tsconfig.json`: clean. With `raster-tsconfig-host.json`: no error in the two changed React files.
- `repo typecheck` did not run (machine memory); `repo test-file` was stopped after 10 minutes without output.

## Not compiled or run
Every other changed Rust file (export scene/gpu/png/lib, Shell staging, draw crate, scene pass, pixels encoder, world registries, source layers, environment, their tests). They only passed a parse check. No GPU render, so shaded surfaces, sample accumulation from real readbacks and the resample cursor are unproven on a device.
