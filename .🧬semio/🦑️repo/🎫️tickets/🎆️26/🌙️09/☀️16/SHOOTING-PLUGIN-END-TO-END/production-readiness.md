# 🎥️ Shooting: state of the published version (2026-12-25)

Published to `~/Documents/3d-to-2d.semio-tech.com`, component of 09:13, bundled 10:09. The build procedure is in `site-release.md`. This report replaces older status claims in `drawing-editor-result.md` and `views-assets-export.md`.

## Checked on the published folder in Chrome

`sh T/site-journey.sh` serves the folder as plain files and drives ten journeys. Journeys 1 to 9 passed in one run; journey 10 passed three times in a row after its test was corrected (see below).

| Journey | Covers |
| --- | --- |
| 1 | cold load and warm reload |
| 2 | example scene: 3D view and live drawing |
| 3 | import GLB, glTF, OBJ, STL, PLY, 20 MB and a damaged file |
| 4 | every change redraws |
| 5 | export SVG, PNG, PDF, ZIP and copy |
| 6 | undo, redo, delete, duplicate, reorder, several shots selected |
| 7 | reload keeps document and 20 MB model |
| 8 | German and English, 390 px touch, keyboard, accessible names |
| 9 | browser without JSPI |
| 10 | select and transform in the 3D view |

Journey 10 changed because the expectation was wrong, not the app: a fitted shot centres its model, so a pure move leaves the drawing as it was (a move under a fixed camera must redraw); Escape works in layers; clicking an active tool puts it away.

## Other checks

| Check | Result |
| --- | --- |
| Shooting TypeScript suite | 366 pass, 0 fail |
| Renderer files of this ticket | 13 of 14 files pass; `operation-fault-settle` does not finish on the live tree (420 s) |
| Shooting native Rust tests | RUST_RESULT |

## Known limits

- The browser needs JSPI; others see a page that explains it.
- Imported models stay in the browser they were imported in.
- "Use current view" in a zoomed orthographic view exports the whole model.
- After a reload an earlier orbit can differ slightly.
- The wider renderer suite had about 300 failing files on the live tree. Tonight's `navigator.languages` bug explains at least three; the rest is not triaged.
