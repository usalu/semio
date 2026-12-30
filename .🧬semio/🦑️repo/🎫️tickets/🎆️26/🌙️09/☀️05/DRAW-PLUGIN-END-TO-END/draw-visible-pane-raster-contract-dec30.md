# Visible-pane raster demand: staged browser contract

The standalone `draw-visible-pane-raster-journey-dec30.mjs` exercises the actual pinned Draw release; it does not replace existing acceptance scripts or use a surrogate engine. It requires the exact staged release manifest/version and Draw Wasm receipt digest, checked before and after the journey. Run only after the current native frontend and stage complete:

```sh
SEMIO_TICKET_DIR='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated' repo tools exec --light node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/draw-visible-pane-raster-journey-dec30.mjs' '<stage-origin/>' en '<generated-output>' '<wasm-sha256>' '<release-version>' '<manifest-sha256>'
```

The output path must allow its report filename within the 256-character path limit. Use a short directory under the ticket generated folder. Run both locales when stages and capacity permit.

The journey inserts the asymmetric PNG into a real drawing, establishes the decoded baseline and visible reference colours, then pans the full 128-world-unit image height outside the canvas and zooms three steps at initial DPR 0.25 (effective scale 0.48828125). After confirming the reference colours are absent, it changes only CDP device scale to DPR 2.048 at the same CSS viewport and observes no detail decode for two seconds. It pans back at the same zoom, holds the 3072×96 decode, checks the baseline pixels, then releases the decoder and checks the sharper result and unchanged reference geometry. The input counter, viewport and DPR must remain unchanged across the detail transition. Sharp independently constructs and inspects the raster controls. Console and page errors fail the run. The separate neutral plan fixture calculates bounded pan gestures; SQLite checks its arithmetic. The helper verifies the pan endpoints hit the actual canvas.

The two-second offscreen interval is bounded evidence, not proof that no later request can occur. The helper observes stable rendered geometry and no subsequent input, rather than reading a committed internal camera value. This is a one-pane path: split-pane isolation remains untested. The initial low-DPR fiducial visibility, UI selectors, pan behavior and timing require an actual pinned browser run; no staged application or browser run was performed for this contract.

Light verification on current source: `draw-visible-pane-plan-dec30.test.ts` and `draw-visible-pane-gate-dec30.test.ts` pass 2 tests and 18 assertions (run 20261230T080904952Z-37640-qw5scg). The gate test uses Sharp PNGs and JSDOM to check the helper interception only, not Draw. The independent receipt negative control `draw-visible-pane-pin-dec30.mjs` refused mismatched Wasm before browser launch (run 20261230T080433680Z-42143-wlev5w). The standalone journey passed Node syntax checking (run 20261230T080904926Z-37641-dm1oq9).
