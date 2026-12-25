# 🎥️ Shooting drawing editor: result

> Status as of 2026-12-25: see `production-readiness.md`; claims below may be outdated.

State 2026-12-23 10:00; live replays still to come. Binding spec: [clean-drawing-contract.md](clean-drawing-contract.md).

## What it does
| Area | Function | Details |
| --- | --- | --- |
| Clean lines | Hidden, visible, outline and crease lines; collinear pieces joined, duplicates removed | [clean-react-drawing.md](clean-react-drawing.md), [clean-svg-export.md](clean-svg-export.md) |
| Fills | One merged region per layer and colour, no seams | [raster-drawing.md](raster-drawing.md) |
| Layers | Source layers kept, optional mapping in the inspector | [layer-inspector.md](layer-inspector.md) |
| Sheet | Size, resolution, scale; SVG in mm, PNG with its resolution | [sheet-and-styles.md](sheet-and-styles.md) |
| Shots | Several at once: duplicate, move, delete, copy and apply styles | [sheet-and-styles.md](sheet-and-styles.md) |
| Views | Standard views, look through a shot, take over the current view, replace assets | [views-assets-export.md](views-assets-export.md) |
| Section | Cut planes with hatch and fill, presets; overlapping cut faces are united | [section-cut.md](section-cut.md) |
| Import | File picker, drop on a window, a notice when a model is too large to sync | [editor-import-and-keys.md](editor-import-and-keys.md) |
| Keys | 1 to 8 for the standard views, customisable | [editor-import-and-keys.md](editor-import-and-keys.md) |

## Evidence
| Check | Result |
| --- | --- |
| Shooting TypeScript suite | 340 pass, 0 fail |
| Shooting native tests | editor 88 pass, 2 fail (fixed, rerun pending); all other binaries pass |
| World native tests | model 21, scene 40, interaction 13, components 3, bridge 5, cursors 6, handle drag 9: all pass |
| Projection, PNG, asset decode | 39, 5 and 10 pass |
| SVG and PNG export, native | single-threaded 39 pass, 4 fail (fixed, rerun pending) |
| Real models | React and Rust SVG equal on nine drawings (hidden lines of one differ by 0.3 %) |
| Plugin component, renderer and shell for WGPU | build running |

## Speed in React, 100,000 triangles (Chromium, target 500 ms)
| Model | First drawing, flat / shaded | New camera, flat / shaded |
| --- | --- | --- |
| Sphere | 219 to 307 / 304 to 411 ms | 43 to 58 / 109 to 150 ms |
| Boxes | 376 to 470 / 402 to 488 ms | 168 to 203 / 183 to 215 ms |
| Pins | 422 to 510 / 444 to 553 ms | 295 to 330 / 492 to 527 ms |

Three of the 36 runs exceed the target: pins on a cold page (510, 553) and one new camera of shaded pins (527). Details: [drawing-speed.md](drawing-speed.md).

## Known gaps
- An import above 193,512 bytes stays on the machine it was made on, because one sync operation carries at most 262,144 bytes; the app says so. Models above 2 MiB are refused. Design: [design-large-models.md](design-large-models.md).
- Vector fills ignore textures.
- Half-transparent fills in WGPU blend in linear space and look lighter than on the web: [canvas2d-wgpu-colour-space.md](canvas2d-wgpu-colour-space.md).
