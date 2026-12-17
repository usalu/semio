# Public Mask Toggle Browser Check

The independent ticket-only probe `mask-toggle-browser.ts` imports a solid 32×32 PNG, creates a 7×5 asymmetric mask through the public keyboard marquee and Inspection “Mask From Selection”, selects Mask as the public edit target, and uses the public Bucket and mask value slider. It then intends to compare every exported PNG alpha through Sharp for mask invert, enable/disable, Undo and Redo.

Run 20261213T062708770Z-12225-6ce0gv created the mask but the test clicked the slider thumb rather than moving its value; it did not test a product failure. Run 20261213T062905133Z-16147-sbg5pp moved the value to 1 but its pointer seed was above the small imported image and did not update the mask. The corrected keyboard seed in run 20261213T063219390Z-21064-cu3n6h changed the mask image and reported Edit applied, but the exported alpha was zero everywhere rather than the hypothesized 35 pixels of alpha 1. This observation is not yet a confirmed compositor defect: the mask image bytes and settled command value must be measured independently before determining whether the test input or product caused it. No invert or enable conclusions are available yet.

The next diagnostic selects value 32 with public slider keys, records the actual encoded mask pixel bytes through a read-only React route, and compares exported alpha; it waits for the browser handover. The existing per-run browser fixture is preserved and no product source was changed.

## Raw Mask Evidence

Run 20261213T063526675Z-24310-uowcn4 drove the public slider to displayed 32 and immediately used keyboard Bucket. The resulting 32×32 mask asset decoded via Sharp to center [255,255,255,31] and outside [255,255,255,0]. PNG alpha was 31 at exactly the intended 35 pixels and zero elsewhere; the test's assumed 32 was wrong for the actual stored mask. The final control value may not have settled before Bucket; this was not yet traced and no defect is attributed. The revised oracle validates the complete decoded mask geometry, anchors expected output to its measured alpha, and will test invert/enable once the browser is handed back.

## Passed Public Controls

Run 20261213T063747481Z-25985-xiyjuo passed on stable 6170. The public slider displayed 32 and the independently decoded mask contained [255,255,255,32] on exactly the 7×5 rectangle and [255,255,255,0] elsewhere. Sharp decoded every exported PNG alpha byte. The partial mask, invert, Undo invert, Redo invert, disable, Undo disable, Redo disable, and re-enable matched their full 512×512 alpha oracles exactly. Disabling also restored the complete baseline RGBA exactly. The final slider value agreed with stored value in this run; the earlier 31 observation remains a possible timing issue, not a confirmed control defect. The diagnostic did not test link or mask transforms. No product files were changed.
