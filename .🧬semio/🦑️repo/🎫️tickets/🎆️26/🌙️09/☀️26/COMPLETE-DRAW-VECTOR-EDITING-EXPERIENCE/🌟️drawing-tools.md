# 🌟️ Drawing tools (2026-12-22)

## Failures first
- **No test of this work has run, and nothing is compiled or type-checked (Rust or TypeScript).** Two local `repo test-file` attempts ended with exit 75 (no sealed snapshot); both fleet calls were refused (`no-cut`: stale replica cut, blocker g1-m10-679). Everything below is written, not run.
- The new `star`, `arc` and `spiral` icons are SVG sources only. The generated icon catalog was not rebuilt (test hold), so they stay blank until the next assets build.
- `🖊️pen/🧪️tests/🔬️unit/🟦️.ts` (not this package) still imports `paper`, which is declared in no `package.json`, so it cannot load.
- The two fixtures in `🧮️geometry` were authored by running the TypeScript code (`🌟️author-tool-fixtures.ts`), so they pin Rust/TS parity only; the Three.js and polygon-clipping oracles judge correctness and have not run.

## What a user can do (written, unverified)
- **Pencil (B):** drag to draw. Corner-aware cubic fit within 2 screen px; releasing within 8 px of the start closes the path. Start and end snap like other geometry (Ctrl/Cmd suspends). Escape cancels; one path layer, one undo step.
- **Long strokes** are never cut off: every 1024 curves the fitting tolerance of the samples still to come doubles.
- **Closing** trims the overshoot only where the closed path still covers it within tolerance.
- **Rounded Rectangle, Regular Polygon, Star, Arc, Spiral:** drag a box; ordinary path layers. Arc and spiral are stroked only.
- **Options**, per canvas window, persisted local-only, EN/DE: corner radius, sides, points and inner ratio, sweep, turns (`setToolOption`), and **Keep Tool Active** (`setKeepToolActive`, default off) for every creation tool including trace.
- **Shift/Alt** on rectangle, ellipse, line and the new shapes: square or 45° steps, draw from the centre.

## Fitting API
`STROKE_*`, `stroke_corners`, `curve_point`, `StrokeFitter::{new, pending, curves, push, finish}`, `fit_stroke` keep their signatures. Added: `StrokeFitter::end(point)`. `STROKE_CURVE_CAPACITY` now marks where the tolerance doubles, not where input stops. The contour fitting that the path operations added to the same module is untouched.

## Files
- `S/🧬️schema/🧮️geometry/{🌟️generators,〰️fitting}` (`🦀️.rs`, `🟦️.ts`, `🧪️tests/🔬️unit`); fixtures in `S/🧪️tests/🧫️fixtures/🧮️geometry`.
- `E/🎮️commands/{🎚️set-tool-option,📌️set-keep-tool-active}`, `E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/{☑️options/🌟️shapes,🎚️config}`, manifest, dispatch table, bounded commands, proof catalog, terminology, `🖥️play-app`.
- Canvas tool: `🛠️canvas-tool`, `🎯️tool-context`, `🖌️drawing-session`, `🧲️snapping`, `↔️canvas-pointer-move`.
- Gesture tests: `E/🧪️tests/🔬️canvas-tool/{🦀️.rs,🟦️.ts}` with `E/🧪️tests/🧫️fixtures/✍️tool-gestures`.
- Icons: `🧰️framework/🔨️modules/🖼️assets/🔣️icons/🔷️shapes/{⭐️star,🌈️arc,🌀️spiral}.svg`.

## To run when the gate is back
TS: the `🧪️tests` of `🌟️generators`, `〰️fitting`, `🔬️canvas-tool`, `🎚️config` (window) and `🪛️utilities/🎬️actions`. Rust: `semio-s-artifact-draw-drawing-geometry`, the canvas-pointer-down (editor tool) crate, and the editor command, utility and window-config laws. Assets build for the icons.
