# 🖌️ Brush, eraser, simplify

## ❌ Failures and gaps first

- **No Rust of mine has been compiled, and nothing in the last round (eraser on shapes, single simplify, batch node modes, gesture and region tests, speed switch, pressure lane tests, glyph-measured eraser) has been run at all.**
- Gesture tests drive the drawing session; pressure through the renderer lanes has its own tests (React `🖱️gesture-sample-lane`, wgpu `🔬️wgpu-canvas2d`), neither run.
- The region computation for erasing a filled layer exists only in Rust. The TypeScript side checks its fixture result against `polygon-clipping`, not against a twin.
- Text under the eraser is detected by its measured layout rectangle, not by glyph outlines, so a pass between two letters counts as a hit.
- The inspector simplify preview disappeared for mixed selections (a regression of mine, fixed: the preview now carries the selected ids).
- A filled layer that mixes open and closed contours is cut as strokes, not subtracted. Cutting a stroked filled layer outlines the cut edges too.
- Brush width follows sample spacing, not timestamps.
- wgpu pressure travels beside the pointer command in a thread-local cell, so a queued pointer intent can carry the pressure of a slightly newer event.
- The brush preview rebuilds the whole outline each frame: linear in the stroke length.
- The publication-authority fixture was far behind the source (28 routes missing). It is now derived from the source's contracts and constants; its audit (`publication-authority-audit`) has not been run.

## ✅ Written

| Area | Where |
|---|---|
| Brush and eraser kernels (Rust, TypeScript) | `🧬️schema/🧮️geometry/🖌️brush`, `🧽️eraser` |
| Pen pressure | React pointer lane, wgpu scene input, `canvasPointerDown` / `canvasPointerMove` |
| Brush and eraser tools (keys `k`, `e`) | canvas tool state `painting`, window options incl. the speed-thinning switch (`setToolOption` with `pressed`), EN/DE |
| Erase operation | `erasePaths` (`🧵️region-job/🧽️erase`): paths **and shapes**; a changed shape becomes a path in the same undo step; text is refused (alone) or named in a notice (beside other layers) |
| One simplify | `simplifyPaths` and preview `simplify` on the fitting module; inspector control for any number of selected paths. `editPath {kind: "simplify"}`, its Douglas–Peucker modules, its job factory, tests and fixtures are deleted; `editPath` is an ordinary bounded command |
| Batch node modes | `editPath {kind: "nodes", indices, mode}`; empty `indices` means every selected anchor on every path, one undo step; inspector section when two or more anchors are selected |
| Region job twin | `publishRegions` knows `erasePaths` and `simplifyPaths`; six shared cases |

## 🧪️ Tests

Passed centrally: `🖌️brush`, `🧽️eraser`, `🌟️generators`, `🪡️contours`, `🧲️snapping`, `🖊️pen` (TypeScript).

`〰️fitting`: one failure left after the rerun, "corners kept". The missing anchor was `[-radius, 0]`, where the last arc chord meets the line at about 1°. That is below the 30° corner rule (`RING_CORNER_ANGLE`), so it is no corner and may merge. The **expectation** was wrong and is corrected (Rust and TypeScript), with a 90° line-to-arc join added that must stay an anchor. The code is unchanged.
