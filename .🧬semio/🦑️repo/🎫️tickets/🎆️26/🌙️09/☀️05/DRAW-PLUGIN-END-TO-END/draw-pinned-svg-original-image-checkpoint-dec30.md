# Draw pinned SVG original-image check

After the pinned visible-pane journey verifies raster sharpening, the same Chromium session exports the one-image drawing as JSON and SVG. The JSON snapshot supplies the admitted image's canonical PNG bytes. The browser parses the SVG as XML, and Sharp checks the embedded image's original extent, RGB samples and opacity. The verifier then requires exact equality with the saved PNG bytes. This makes the check independent of both preview resolution and any input metadata that Draw strips during image admission. The acceptance report records the PNG extent and byte count and retains the SVG under the generated journey directory.

Three independent verifier tests passed in `20261230T093312832Z-99078-63s8tf`. They accept the original PNG and reject an empty data URI, lower resolution, changed pixels, and a pixel-identical re-encoding. The journey passed the Node syntax check and the pinned acceptance command tests remained green. This verifies the check itself. Neither browser download has run against a fresh production candidate.

The owned SVG download is a different entry point from the workflow vector media output. The native regression for the latter remains pending. See [pinned browser audit](draw-live-pinned-svg-acceptance-audit-dec30.md) and [Draw JSON export shape](draw-json-export-shape-dec30.md).

The existing acceptance and promotion receipts are still live. The current candidate manifest check found no release, and the local Pages checkout still contains the prior preview.
