# R309 viewport rendering

The GitHub Pages checkout holds R309. Its nine files total 6,684,808 bytes and match manifest `51caa93a41a81d24307cf7b78e50415bd777edde26da920962e872e1f28cc09a`. The user retains commit and push.

The renderer marks projected vertices only on meshes whose bounds can extend beyond the canvas and its stroke margin. A triangle can skip sorting and painting if all three vertices lie beyond the same edge. The margin covers selected outlines and antialiasing. Section rendering and exact vertex snapping keep their existing face path. Whole-mesh rejection, stable depth order, picking, render progress, and cancellation still use their original owners.

Chromium 156.0.8078.4 ran six interleaved zoomed trials on the original buildingSMART reinforcing assembly. Fit, zoomed orbit, selected highlight, and wireframe images matched byte for byte. All runs picked #222 and downloaded the original IFC bytes. R308 had a median of 598 ms and 467,908 stroke calls per orbit. R309 had a median of 567 ms and 451,333 calls. The comparison covers one instrumented local scene. An earlier implementation checked each triangle directly and ran more slowly, so the staged implementation reuses the marks on shared vertices.

At 390 CSS pixels with two device pixels per CSS pixel, four interleaved runs also matched the final images, #222 selection, diagnostics and download bytes. Orbit medians were 696 ms for R308 and 707 ms for R309. The mobile scene made nearly the same number of stroke calls and did not show a speed improvement (`20261230T041144803Z-26065-t5xfbm`).

| Evidence | Managed run |
| --- | --- |
| Original owner reproduces excess painter work | `20261230T040108157Z-94877-14fedt` |
| Earlier triangle-by-triangle candidate parity with slower median | `20261230T040328378Z-1549-b0zpag` |
| Final paired Chromium parity and measured reductions | `20261230T040509636Z-5859-flsp9v` |
| Conservative geometry cases validated by Ajv and independently reproduced with Three.js extent intersection, 2 cases and 7 assertions | `20261230T040538732Z-7178-o9oqf8`, ordinary `20261230T040734672Z-12715-7igo79` |
| Stock Firefox 162.0.1 exact area and volume Undo/Redo, unchanged quantity raster, authored opening and native PNG download | `20261230T040734678Z-12714-zgfxei` |
| Actual Pages checkout served in Chromium, startup retry, accessible IFC2X3 editing and draft replay, 4 cases and 34 assertions | `20261230T040914861Z-18065-56hbcp` |
| Five-second network outage in Chromium while editing, painting, downloading and saving a draft, followed by exact replay and Undo | `20261230T041644480Z-41083-ax0v4d` |
| Exact Chromium camera, pinch, snapping, wireframe, frame-stop focus, textures, section, PNG, terrain and selection repaint, 12 cases and 84 assertions | `20261230T040613692Z-8807-mrvhvf` |
| Strict TypeScript on candidate and ordinary source | `20261230T040445612Z-4801-pfqty3`, `20261230T040703838Z-11161-4ri0uh` |
| Exact two-build authentication and ordinary bytes | `20261230T040548095Z-7644-euo0js`, `20261230T040703840Z-11162-s4dijj` |
| One guarded renderer source update and staged checkout audit | `20261230T040645030Z-10200-9qx5cy`, `20261230T040711735Z-11567-t3ovtb`, `20261230T040724468Z-12174-m9fidi` |

All 14 R309 slices passed against ordinary-source package bytes. Verification `20261230T041705266Z-41826-7sml0c` confirms 418 cases, 15,124 assertions and 267 files in `20261230T040711730Z-11568-z7ar16`. R308 previously passed 416 cases, 15,117 assertions and 266 files. [R308 release](ifc-r308-release.md) · [Production gates](ifc-production-gates.md)
