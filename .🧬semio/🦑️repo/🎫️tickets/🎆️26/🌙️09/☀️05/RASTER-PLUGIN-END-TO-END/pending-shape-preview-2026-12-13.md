# Pending Shape Preview

The React raster overlay captures rectangle, ellipse, and lasso geometry at selectPixels dispatch and draws it in blue dashes until its owning receipt settles. It clears the preview on cancellation request or witness, tool/layer/selection and viewport changes, and dispatch replacement. The existing committed span overlay remains authoritative. Wand and other selection commands produce no inferred shape. The existing pending flag remains the dispatch lock, while a token guards preview cleanup from a stale receipt.

Mounted React regressions were added to selection-focus using existing language-neutral selection-intent and keyboard-lasso fixtures. They cover all three pointer geometries, keyboard lasso, Escape, tool changes and refused/applied settlement. The fixture's existing Sharp SVG checks independently validate geometry.

TDD run: repo test-file exited 2 before collecting tests because it routed to an unloadable CAD Vitest config (run 20261213T160553011Z-1421-nwtrta; snapshot sha256:64726e2bb991). A focused ticket-local Vitest config ran the complete mounted React suite: 88 passed, 0 failed (repo capacity run 20261213T160954755Z-16241-hvq588). Earlier focused runs exposed test assertion issues (ambiguous status nodes and intermediate frame capture), which were fixed before this passing run. The repo typecheck was cancelled while waiting for capacity to avoid a 4 GB compiler reservation ahead of the focused test.

## Actual React preview

Headed run `20261213T161039358Z-18965-26r70r` on normal React 6186 exited 0 with settled Bucket before the three selection gestures. Pointer marquee showed the blue pending geometry after 19 ms, pointer ellipse after 10 ms, and keyboard lasso after 23 ms. Each independent cursor captured the image-editor status during the blue pending preview and verified that it differed from the black and white committed contour. The final contour appeared after 9,874 ms, 41,990 ms and 34,999 ms, respectively. All three blue previews disappeared after the result, Escape cleared the committed contour, and the original source asset was unchanged. These times describe this fixture and do not imply faster canonical completion.

The production overlay and maintained mounted test were saved and read back exactly by `20261213T161026500Z-18681-3l3hyy`, recovery SHA `3d84cd8e2c8a5e9cbaefdaf474fcb531bf4a70da890b5a3688f547e7cbe629f3`.
