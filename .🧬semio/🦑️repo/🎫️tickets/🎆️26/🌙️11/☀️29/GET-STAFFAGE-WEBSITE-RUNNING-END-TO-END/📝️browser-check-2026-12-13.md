# 🌐️ Browser check of the trial release build, 2026-12-13, 04:03 to 04:13

Build of 04:02 (peak footprint 1752 MB, 880 s), served on port 6073 in the built-in browser. This is a trial: the final build follows the open modelling, the compact clip export and the page titles, and is checked again.

| Check | Result |
|---|---|
| `check-release-artifact.mjs --require-current` | pass: 390 asset modules, 1950 style renditions, no drift, no leftover markers |
| Overview, category `houses` | load, 8 of 8 houses |
| 8 houses × 6 styles, light solid, side elevation, 1:100 | 48 of 48 draw; no error, no rejected promise, no alert; 0.9 to 10.1 s per change |
| Futuristic hillside house | not cropped |
| 3D model, thermal view (garden-veranda-house) | draw |
| German | complete on the pages seen |
| Mobile 375 × 812 (twin-cantilever-house, hawthorn) | draws, no sideways scrolling |
| Exports, street-court-house in manga | SVG, PDF, DXF, DWG, GLB, FBX, model JSON, 3D ZIP: file made, right signature |
| Exports, bar-stool | PNG ZIP, MP4, WebM: file made, right signature |
| Cursor images | all 24 referenced files present |

Limits: file signatures and sizes were checked, the exported files were not opened in other programs here. The 48 combinations were checked by script (element count, errors); six pictures were looked at. Other views, scales and architectural drawings of the houses were not opened.

Found and changed: the document title named only the kind of page ("Asset"). It now names the asset, category or collection (`🗺️routing/🏷️title`, test `🏷️page-title`); not in this build yet.
