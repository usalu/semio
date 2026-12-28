# Raster touch viewport smoke

Run this command from the workspace root after packing the candidate.

```sh
SEMIO_LANGUAGE=en repo capacity run --memory=2048 --cpu=1 -- repo tools exec bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/raster-device-smoke.ts' '<packed-site-folder>'
```

The smoke check serves the candidate with the canonical static host and runs isolated Playwright Chromium touch contexts at the phone and tablet sizes in `device-smoke-fixture.json`. It waits for the shell to start, dismisses onboarding, verifies that the editor and canvas are visible, and uses touch to choose the empty example. It checks for the Background layer and verifies that a tap on the canvas reaches the editor. Page exceptions and worker faults fail the check. Ctrl-C cancels the run.

The check targets the editor's current English accessible names, Example listbox, and Raster composite and layer attributes. Passing covers Chromium viewport layout and touch delivery. Physical-device behavior, other browser engines, screen-reader use, and pixel-changing touch strokes require separate verification.

The fixture passed one test and nine assertions. Bun parsed the runner. Mounted results are pending a packed candidate.
