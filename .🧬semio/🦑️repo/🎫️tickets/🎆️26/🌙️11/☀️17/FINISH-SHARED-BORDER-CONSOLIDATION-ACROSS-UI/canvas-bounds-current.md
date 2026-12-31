# Canvas2d shared bounds import

Restored the missing shared transformed path extrema primitive used by the retained canvas effects content box. It includes affine-transformed line, quadratic and cubic extrema and SVG elliptical arc extrema; arc center conversion follows the existing path-flatten implementation. The existing JSON fixture included malformed segments without the required `kind` and asserted control-point hulls rather than path extrema; it now uses valid authored segments and an exact quadratic example.

The requested registry utilities suite passes: 1 file, 56 tests. Combined focused Bun verification passes 8 tests, including a dense Three.js cubic bounding-box oracle, swept arc apex, SQLite line extrema, transformed images, and anchored layers. HEAD has no tracked copy of the missing module; `git log --all` was obstructed by a broken remote ref.

## Files

- [📐️bounds/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/◻️2d/🛤️path/📐️bounds/🟦️.ts)
- [🧪️tests/extrema.test.ts](../../../../../../../🧰️framework/🔨️modules/◻️2d/🛤️path/📐️bounds/🧪️tests/extrema.test.ts)
- [📌️viewport-anchored/🔣️.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/📌️viewport-anchored/🔣️.json)
