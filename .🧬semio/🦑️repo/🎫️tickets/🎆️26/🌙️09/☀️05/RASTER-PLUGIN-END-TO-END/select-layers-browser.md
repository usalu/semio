# Public Select Layers Diagnostic

Run `20261213T064725017Z-32815-kvy9co` against 6170 imported two overlapping 32 × 32 layers. The first was opaque green; the second had a transparent left half and an opaque red right half. The canvas displayed both sampled colors, and the layer witness confirmed separate IDs. Public Select Layers was activated with `v`, then clicks were attempted on green, red, and Shift-green.

This diagnostic did **not** establish layer-picking behavior. The observational hook saw no pick target callback, and the rendered selection stayed at the first imported layer ID. The panel toggles and canvas geometry may have interfered with the synthetic click locations. The test does not distinguish an invalid input setup from an application defect. The opt-in workflow now fails if a target is not observed; its provisional later logging must be upgraded to exact ID assertions before it can count as a regression check. No product files were changed.

## Browser reproduction and fix

In the headed follow-up, the expected three-item overlap menu opened, containing the two image layers and the background. Chromium's real click on its lower-image menu item was intercepted by `[data-paint2d-input]`, and the callback never ran (20261213T065118325Z-35508-gbax4e). The shell portal deliberately has `pointer-events: none` so empty portal space leaves canvas controls usable. The pick menu now explicitly restores pointer events within its own bounds.

Headed run 20261213T065330073Z-36826-8vtngl verified the inlet gesture was unblocked, each menu item was the top hit-test target under the cursor, and the menu emitted the exact selected image layer IDs. The rendered selection independently matched lower, upper, then both after a Shift pick. The run decoded the source PNG with Sharp and confirmed both layer colors were visibly present. This took place on the relevant normal React preview at port 6170.
