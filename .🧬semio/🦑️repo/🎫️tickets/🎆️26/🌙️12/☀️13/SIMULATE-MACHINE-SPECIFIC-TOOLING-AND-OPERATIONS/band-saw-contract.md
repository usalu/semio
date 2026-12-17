# Band Saw Contour Contract

The initial exact operation accepts a certified aligned rectangular timber stock and three world top-face picks: entry on one edge, an interior arc point, and exit on a neighboring edge. The persisted pose is the entry and the path stores the three XY offsets, beginning at zero. The machine capability persists kerf, blade width, minimum turn radius, throat depth, and maximum height. Replay proves the circular arc, height and turning-throat envelope before splitting the stock with the actual kerf. Unsupported geometry is refused.

The placement gesture keeps the first two points in per-window ephemeral state and commits one event only after the third point passes the same selected-piece and insertion-cursor proof used by preview. Cancellation clears both points. The rendered outline comes from the admitted plan’s center, radius, sweep and two kerf offsets, with an upright blade at the current contact. These constraints intentionally do not claim arbitrary freehand contours or nonrectangular stock.

Staged scripts `stage-band-model.mjs`, `stage-band-catalog.mjs`, and `stage-band-gesture.mjs` generate partial patches only. They are not a complete or applied feature: native and TypeScript SQLite and Flow projections, descriptors, preview, exhaustive arms, interaction tests, and current-core rebasing remain.
