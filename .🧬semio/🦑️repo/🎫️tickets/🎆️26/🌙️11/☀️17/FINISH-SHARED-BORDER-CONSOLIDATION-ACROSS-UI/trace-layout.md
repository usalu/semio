# Stationary 2D trace layout

The [2D overlay](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/⏯️tool-run-trace/🟦️.tsx) now schedules one frame for pending element resizes, window resizes and appearance changes. Changing the appearance clears its palette. Unmounting releases the observer, window listener and scheduled frame. Static traces with reduced motion stay idle between updates.

The [viewport cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⏯️tool-run-trace/🧪️tests/windows.json) failed first because the backing surface kept the first size. The [mounted regression](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⏯️tool-run-trace/🧪️tests/🟦️.test.tsx) and the existing shared, Board, Canvas and World checks passed 14 tests across four files. The selected TypeScript check found no errors in 24 roots. Vitest warns about multiple Three.js instances.

The [Chromium probe](trace-layout-browser.cjs) uses the framework ledger to encode a centered 2D placement, a real Path2D and the browser canvas. The general round-trip lane did not produce visible pixels in this probe. After resizing a 320×240 pane, the center was opaque and the corner transparent at all three scales.

| CSS size | Scale | Backing pixels |
| --- | --- | --- |
| 216×125 | 1 | 216×125 |
| 145×93 | 1.5 | 218×140 |
| 145×93 | 2 | 290×186 |

The browser check uses a focused UI bundle with unavailable server I/O and checks placement, not palette color. The mounted test verifies theme invalidation. The five native checks listed in [the input report](utility-registers.md) are still waiting for memory.
