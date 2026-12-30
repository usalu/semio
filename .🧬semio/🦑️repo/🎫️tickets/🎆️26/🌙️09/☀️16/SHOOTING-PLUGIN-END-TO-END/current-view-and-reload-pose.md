# 🔲️ "Use current view" framing and the view after a reload (2026-12-28)

## Causes
- Framing: a posed parallel view was fitted to the model on purpose, because the program did not know the viewport its zoom counts pixels of. A posed perspective view kept its zoom, which is wrong when the shot frame is narrower than the view. The frame guide itself was not the sheet's aspect (CSS let it cover the whole view), so it showed nothing.
- Reload: the published build (`~/.rb/shooting`) holds no kept view at all; a reload shows the program's camera and fits it anew. In the live tree the kept view could lose against the program's own camera arriving after it, and a framing revision that settled after the mount started a second fit.

## Fix
- The React host sends the viewport with `setCamera` when the scene has a shot frame (and once per resize, `resized: true`); the editor keeps it in its local transient. "Use current view" and "View through shot" convert the zoom through the frame (`shot_zoom_factor` / `worldShotZoomFactorV1`). The auto-fit fills the frame.
- `IconShotFrame` uses container units.
- The kept view stores the framing revision it was seen at; the program's echo of the kept pose does not reattach the camera.

## Vectors
`current-view-vectors.mjs <fixture>` writes the three.js values of the current-view fixture.

## Open
- The wgpu renderer draws no shot frame and sends no viewport: a posed parallel view is still fitted there.
- Rust is not compiled. Journeys 13 and 14 need a rebuilt site.
- A kept view needs a saved document; the untouched example has no identity and opens fitted.
