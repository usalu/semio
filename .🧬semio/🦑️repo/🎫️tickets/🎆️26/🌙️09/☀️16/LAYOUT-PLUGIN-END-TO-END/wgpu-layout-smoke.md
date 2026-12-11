# WGPU Layout Smoke

Run against an already published and serving WGPU Layout URL, from the workspace root:

```sh
SEMIO_PROBE_URL='http://127.0.0.1:6179/?plugin=layout&example=demo' repo tools exec bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/wgpu-layout-smoke.mjs'
```

The URL must identify the actual WGPU server; the port here is an example. The wrapper validates explicit Layout and Demo selection and invokes the existing ticket journey with `--large-sheet-preview`. It writes a report, console evidence and screenshots below the ticket's `🗑️generated` output area. `SEMIO_PROBE_OUT` selects its output name. The journey supplies a 600-second cancellation deadline and uses repo-provisioned Chromium.

This targets the WGPU canvas `#semio-wgpu-canvas` and WGPU accessibility mirror, not React selectors. It requires the Layout ready beacon and a focused Blueprint owner with nonempty canvas, checks a screenshot for nonuniform rendered canvas pixels, and checks exact Demo artifact rows. Its fixture mode edits page dimensions to 8192 × 4096 and adds 32 fixture rectangles through real WGPU controls; SVG export is independently parsed against all fixture rectangles. `verifyLargeViewport` then correlates real wheel and pan inputs with the Blueprint camera, detects changed pixels in its scene rectangle, and requires three stable captures. It checks SVG bytes remain unchanged after motion.

The boot witness proves that an editor owner was available and visibly painted after navigating to Demo; it does not exercise a separate New Editor action. The large-sheet SVG oracle proves authored document/export geometry, and the viewport witness proves changed stable Blueprint pixels; they do not prove every authored rectangle was visibly painted. A stronger renderer proof should compare a controlled before/after pixel region around one known authored rectangle, or inspect a documented renderer draw receipt tied to its exact frame and compare independent reference pixels. Neither must be inferred from canvas dimensions, accessibility rows, or SVG bytes alone.

Source inspection only; this harness has not been run against the published server and no WGPU build was started.
