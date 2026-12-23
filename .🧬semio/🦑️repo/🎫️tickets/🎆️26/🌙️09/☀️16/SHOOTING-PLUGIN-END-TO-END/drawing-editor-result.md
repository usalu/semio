# 🎥️ Shooting drawing editor: result

State 2026-12-22 22:25. Binding spec: [clean-drawing-contract.md](clean-drawing-contract.md).

## What it does
| Area | Function | Details |
| --- | --- | --- |
| Clean lines | Hidden, visible, outline and crease lines; collinear pieces joined, duplicates removed | [clean-react-drawing.md](clean-react-drawing.md), [clean-svg-export.md](clean-svg-export.md) |
| Fills | One merged region per layer and colour, no seams | [raster-drawing.md](raster-drawing.md) |
| Layers | Source layers kept, optional mapping in the inspector | [layer-inspector.md](layer-inspector.md) |
| Sheet | Size, resolution, scale; SVG in mm, PNG with its resolution | [sheet-and-styles.md](sheet-and-styles.md) |
| Shots | Several at once: duplicate, move, delete, copy and apply styles | [sheet-and-styles.md](sheet-and-styles.md) |
| Views | Standard views, look through a shot, take over the current view, replace assets | [views-assets-export.md](views-assets-export.md) |
| Section | Cut planes with hatch and fill, presets | [section-cut.md](section-cut.md) |

## Evidence
| Check | Result |
| --- | --- |
| Shooting TypeScript suite | 314 pass, 0 fail (25 files), repeated after all merges |
| React shot frame in Chromium | 3 pass; the badge of the WGPU renderer now follows the React design |
| Shooting Rust type check, native with tests and wasm32-wasip2 | 1052 units, 0 failed |
| Shooting native tests (15 binaries) | first run 442 pass, 12 fail; see below |
| Projection, PNG, SVG export harnesses | 36, 5 and 29 pass |
| Real models | React and Rust SVG equal on nine drawings (hidden lines of one differ by 0.3 %) |

## Speed, 100,000 triangles (target 500 ms)
| Model | Rust flat / shaded | React first / new camera |
| --- | --- | --- |
| Sphere | 172 / 266 ms | 892 / 499 ms |
| Boxes | 473 / 610 ms | 843 / 556 ms |
| Pins | 636 / 798 ms | not measured |

The target is met only in part.

## Known gaps
- No drag and drop import; model import is limited to 2 MiB.
- No keys for the standard views.
- Vector fills ignore textures; overlapping cut faces are not merged.
- The WGPU badge is not mirrored for right to left languages.
