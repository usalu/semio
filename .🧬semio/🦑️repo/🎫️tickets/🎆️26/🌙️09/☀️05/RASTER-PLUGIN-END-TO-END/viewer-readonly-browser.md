# Viewer Read-Only Browser Fixture

Earlier normal React evidence switched to Viewer, rendered the edited image and returned to an identical export. It did not attempt editing input while Viewer was active. This ticket fixture extends that workflow: after a real Brush edit and switch to Viewer, it clicks the Viewer image, presses B and Enter, checks that the editor application is not visible and the rendered layer state and image asset remain unchanged, then returns to Editor and compares the complete exported PNG with the pre-Viewer edited image.

The fixture does not establish Viewer zoom, navigation, copy, screen-reader traversal or history isolation. Syntax and workflow anchor verification passed in `20261213T175031019Z-22633-1tjk0d`. No browser was started; actual Viewer behavior is unverified.

```sh
RASTER_BROWSER_HEADED=1 repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/viewer-readonly-browser.ts' http://127.0.0.1:6186
```

## Headed verification

Headed normal React run `20261213T181519016Z-1910-m30myb` exited zero on 6186. After a real Bucket and Brush edit, the test opened Viewer, clicked the image and pressed B and Enter. No editor application appeared. The layer JSON and source asset identity remained exact, and the complete 512 × 512 export after returning to Editor matched the edited image. This check covers those specific editing attempts.
