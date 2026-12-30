# Escape during a held crop

When the crop rectangle was still equal to the original canvas, Escape treated the tool as idle even while a pointer gesture was active. Subsequent pointer movement and release therefore changed the crop after cancellation, and Enter could submit the shifted rectangle. The mounted red test observed x=-246 instead of the original x=-256 (run `20261228T143945734Z-8056-xgbmi3`).

`🔄️transform/🟦️.tsx` now includes pointer ownership in its crop idle check, so Escape cancels the gesture and resets the rectangle before and after pointer movement. The focused JSDOM test checks both cases, the idle Escape propagation, and the original crop using a language-neutral JSON fixture and `gl-matrix` oracle: 2/2 pass (run `20261228T144022968Z-8899-u8isf5`). No browser test was run.

The production file is `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🔄️transform/🟦️.tsx`; the new test and fixture are in `🔄️transform/🧪️tests/⎋️crop-cancel`. The test configuration is ticket-local `crop-cancel.vitest.config.ts`. Frozen B and Pages were untouched.

Both focused mount cases passed after the surgical frozen mirror. Live `20261228T144355435Z-13837-g2rr2g` and frozen `20261228T144355436Z-13838-ebcgxh`.
