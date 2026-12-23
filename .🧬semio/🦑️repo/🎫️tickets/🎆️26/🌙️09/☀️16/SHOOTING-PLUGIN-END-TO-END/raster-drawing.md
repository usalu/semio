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

## Equal depth: PNG and SVG show the same surface

**Cause.** The disagreeing surfaces of the house are exactly coplanar (East_1 / First_slab_2 and East_2 / First_slab_1 at identical depth). The vector fills let the lowest paint index win, which is ranked by colour and so arbitrary; three.js (less-or-equal, later draw wins) showed the later slab. Snapping x/y to 1/1024 px while keeping corner depths also broke ties between differently cut coplanar faces. Depth precision (near 0.1, far 10000; WGPU far beyond 500000) was not the cause of the house defect but left too little room for any tie offset.

**Rule.** Contract, "Assembly", step 7: the surface first in document order is in front.

**Verified.** `🧪️tests/🤝️raster-agreement` (fails without the offsets: about 30 % of flat pixels differ), regions fixture cases `coincident-paints` and `coplanar-tessellations` in TypeScript and Rust (isolation build), house / metabolism / components: 0 differing flat pixels.

**Not compiled.** `fit_export_depth` (World host render) and `ranked_depth_range` (WGPU material encoding): parsed by rustc only, never type-checked or run on a GPU. The Rust SVG exporter is assumed to add surfaces in primitive order.

**Limits.** WGPU ranks material draws within one mesh; coplanar faces of one primitive or of a non-authored mesh keep draw order (same material there). Surfaces closer than 2^-17 of the depth span per rank of distance count as equal in the WGPU PNG, a wider window than in the SVG.

Run here with `--preload ./…/raster-agreement-preload.ts` (installed Chrome; the Playwright Chromium 1248 is not provisioned).

## Seam backing

Contract section "Seam backing". Code: the region kernels (`🗺️fill-regions` `back()` / `step().backings`, `🗺️regions` `back()` / `take_backings()`), regions fixture cases `backing-*`.

Shaded sphere, backings added to the markup (`raster-seam-size.ts`): 2k triangles 32 %, 20k 15.5 %, 100k 9.0 %. Coarse models with colours far apart get about one backing per colour (house without lines: 45 to 106 KiB). Longest rim call 1.6 ms.

`📐️projection/🫗️backing` (`Seams`) is the earlier union from loops; the Rust SVG exporter still calls it. Delete it with `backing-isolation.py` once the exporter uses `back()` / `take_backings()`.

The three.js depth slope per rank is 1/16: SwiftShader needed more than 1/64.

## Speed, framing and line parity (2026-12-22)

- Regions: each cell is visited front to back and stops behind the opaque front face; regions are ordered by a binary heap and handed out one by one.
- Occluders (Rust): each cell's faces sorted by depth on first use; cell ranges cached per face.
- Contacts: the face tree is descended against itself, so each pair of faces is met once.
- Rust exporter: mesh lanes are copied page by page instead of one locked read per scalar; markup pieces are single loops.
- Framing: exact vertex bounds (`icon_render_fitted_pose`, `iconModelBounds`); fixture cases `*-fit-rotated-box`.
- Line parity: contact and topology tolerances have an `f32` noise floor. House hidden lines 52181/52181, components 12906/12870 (Rust/React).
- Rust export at 100k (flat/shaded, ms): sphere 172/266, boxes 473/610, pins 636/798; longest step 2.3 ms.
- React export at 100k (cold/camera change, ms): sphere 892/499, boxes 843/556. Longest main-thread block 6 to 84 ms.
- Scripts: `linework-isolation.py`, `hidden-line-difference.mjs`.
- Open: pixel tests fail since the drawing SVG got `width`/`height` in mm (they assume pixels).
