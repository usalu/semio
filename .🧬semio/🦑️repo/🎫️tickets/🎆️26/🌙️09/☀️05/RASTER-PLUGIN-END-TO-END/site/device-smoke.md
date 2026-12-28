# Raster touch viewport smoke

Run this command from the workspace root after packing the candidate.

```sh
SEMIO_LANGUAGE=en repo capacity run --memory=2048 --cpu=1 -- repo tools exec bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/raster-device-smoke.ts' '<packed-site-folder>'
```

The smoke check serves the candidate with the canonical static host and runs isolated Playwright Chromium touch contexts at the phone and tablet sizes in `device-smoke-fixture.json`. It waits for the shell and opening cover, dismisses onboarding, verifies that the editor and canvas are visible, and uses a trusted tap to add a pixel layer. It checks that a trusted touch at the canvas center reaches the surface or its editing overlay. Page exceptions and worker faults fail the check. Ctrl-C cancels the run.

The fixture passed one test and nine assertions in `20261228T044202328Z-8015-7uku1y`. The two mounted viewport cases passed in `20261228T045453384Z-30127-no6nfv`. The acceptance entry point runs these cases after the desktop scenarios and settled drawing tools. These browser-emulated viewports cover responsive layout and touch delivery.
