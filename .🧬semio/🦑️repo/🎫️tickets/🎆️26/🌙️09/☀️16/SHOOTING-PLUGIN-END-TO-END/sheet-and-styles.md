# Sheet size, scale, shot editing and styles (2026-12-22)

## Sheet and scale
- Shot fields `resolution` (dpi, 1..2400, absent = 96) and `scale` (1:n, 0 < n ≤ 1 000 000, absent = fitted). Millimetres = px / dpi × 25.4.
- Mutation `set-shot-sheet` (binary tag 34). Inspector fields `widthMm`, `heightMm`, `resolution`, `scale`; a new resolution keeps the millimetres. `scale` acts on parallel views only.
- Both renderers: SVG `width`/`height` in mm with a pixel `viewBox`, PNG `pHYs`, line widths × dpi/96. PNG shots carry the same drawing settings as SVG shots.

## Editor
- New shot: SVG 1200×900, rectangle, fitted, current view.
- Commands `duplicateShots`, `deleteShots`, `moveShots` (`up`/`down`), `toggleShotSelection`, `applyShotStyle` (`lineDrawing`, `hiddenLine`, `tones`, `shaded`), `copyShotStyle`.
- The inspector edits all selected shots and shows mixed values.

## Consumers of the millimetre header
- Tests rasterize with the `viewBox` size (`IconRenderHost/🧪️tests/🧫️fixtures/📐️pixel-sized`).
- The WGPU frame-worker SVG preview decoder accepts the mm header. Other consumers size by request pixels or `viewBox`.

## Verification
No Rust was compiled through the workspace (`rustc -Zunpretty=normal` parse only).

## Open
- `🖼️frame-presentation` (Chromium layout) fails: footer position off by 71.9 px with installed Chrome; not traced to this work.
- Generated schema catalogs (`schema-catalog.json`, `schema-document-index`) do not list `set-shot-sheet`.
